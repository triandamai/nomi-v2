package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBareField
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsMenu
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.DsToggle
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.MenuEntry
import ai.nomi.designsystem.ds.chat.DislikeReason
import ai.nomi.designsystem.ds.chat.MoveProject
import ai.nomi.designsystem.ds.chat.ShareScope
import ai.nomi.designsystem.ds.chat.ShareSettings
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// Flow / Mobile Chat (frontend-new `ds/thread/Phone{Approval,Connect,Dislike,Form,Move,Run,Share,SignedOut}Sheet.svelte`): the phone chat's
// bottom sheets, on phase 1's DsBottomSheet. The clarify sheet is in PhoneClarifySheet.kt. Where the web posts a form or follows a link (Connect,
// Sign in) the sheet takes the callback; the share targets open through the platform's URI handler, and the phone's own share ("More") is
// drawn only when the page gives it.

/** Finds the move sheet's search box in tests. */
const val PHONE_MOVE_SEARCH_TAG = "phone-move-search"

private val BodySide = 16.dp
private val ApprovalGap = 10.dp
private val ApprovalFieldTop = 8.dp
private val ApprovalFieldBottom = 7.dp
private val ApprovalFieldGap = 12.dp
private val ApprovalKeyWidth = 64.dp
private val ApprovalBodyLine = 23.sp
private val ApprovalAttachPadX = 12.dp
private val ApprovalAttachPadY = 10.dp
private val ApprovalAttachGap = 10.dp
private val ApprovalAttachGlyph = 18.dp

private val ConnectGap = 14.dp
private val ConnectLeadGap = 12.dp
private val ConnectTile = 48.dp
private val ConnectTileGlyph = 22.dp
private val ConnectLeadLine = 21.sp
private val ConnectLineGap = 10.dp
private val ConnectLineGlyph = 16.dp
private val ConnectButtonGlyph = 16.dp

private val DislikeGap = 14.dp
private val DislikeChipGap = 8.dp
private val DislikeChipHeight = 36.dp
private val DislikeChipPad = 14.dp
private val DislikeChipInner = 6.dp
private val DislikeChipGlyph = 14.dp
private val DislikeNoteHeight = 84.dp
private val DislikeNotePad = 11.dp
private val DislikeRowGap = 12.dp
private val DislikeRowLines = 2.dp
private val FieldRing = 3.dp

private val FormGap = 14.dp
private val FormTop = 4.dp
private val FormLabelGap = 6.dp
private val FormFieldHeight = 44.dp
private val FormFieldPad = 11.dp
private val FormFieldGap = 8.dp
private val FormErrorGlyph = 14.dp
private val FormCheckBox = 22.dp
private val FormCheckGlyph = 14.dp
private val FormCheckGap = 12.dp
private val FormChevron = 14.dp
private val FooterGap = 8.dp
private const val SEGMENT_MAX = 4

private val SegmentsPad = 3.dp
private val SegmentHeight = 34.dp
private val SegmentRing = 1.dp

private val MoveGap = 8.dp
private val MoveSearchHeight = 40.dp
private val MoveSearchPad = 12.dp
private val MoveSearchGap = 8.dp
private val MoveSearchGlyph = 16.dp
private val MoveRowHeight = 54.dp
private val MoveRowGap = 12.dp
private val MoveRowGlyph = 18.dp
private val MoveNoneX = 4.dp
private val MoveNoneY = 12.dp
private val MoveNoteGap = 8.dp
private val MoveNoteTop = 6.dp
private val MoveNoteBottom = 4.dp
private val MoveNoteGlyph = 14.dp
private val MoveNoteGlyphTop = 2.dp
private val SheetRing = 2.dp

private val ShareGap = 12.dp
private val ShareExcerptPad = 12.dp
private val ShareExcerptLine = 20.sp
private const val SHARE_EXCERPT_LINES = 3
private val ShareRowGap = 12.dp
private val ShareRowLines = 2.dp
private val ShareTargetsTop = 4.dp
private val ShareTargetsGap = 8.dp
private val ShareTargetWidth = 65.dp
private val ShareTargetTile = 52.dp
private val ShareTargetGlyph = 22.dp
private val ShareTargetGap = 6.dp

private val GrabberRow = 20.dp
private val GrabberWidth = 36.dp
private val GrabberHeight = 5.dp
private val SignedOutTitleTop = 2.dp
private val SignedOutTitleBottom = 12.dp
private val SignedOutBodyLine = 23.sp
private val SignedOutGap = 12.dp
private val DraftPadX = 12.dp
private val DraftPadY = 10.dp
private val DraftGap = 10.dp
private val DraftGlyph = 14.dp

private val RunGap = 8.dp
private val RunFooterTop = 8.dp

private val Sheet = Modifier.fillMaxWidth().padding(horizontal = BodySide)

// Approval

/** One row of what an approval would send: its name and value. */
data class ApprovalField(val key: String, val value: String)

/**
 * Plan → approve → act, step 5: everything an approval would send, in full, before it goes ("Send this email? · Tara · via your Gmail"). Each
 * field a row 12 apart over a hairline, the message, the attachment in mono on an outlined row, then the one button (off while [busy]). The
 * pen's "Don't ask again" switch and Edit are left out: the backend can't scope the first to a recipient or take edited input yet.
 */
@Composable
fun PhoneApprovalSheet(
    open: Boolean,
    title: String,
    fields: List<ApprovalField>,
    approveLabel: String,
    onApprove: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    body: String? = null,
    attachment: String? = null,
    busy: Boolean = false,
) {
    DsBottomSheet(open, onClose, title, modifier, subtitle) {
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(ApprovalGap)) {
            fields.forEach { field ->
                Column {
                    Row(Modifier.padding(top = ApprovalFieldTop, bottom = ApprovalFieldBottom), horizontalArrangement = Arrangement.spacedBy(ApprovalFieldGap)) {
                        DsText(field.key, Ds.phoneSm, Ds.text3, Modifier.width(ApprovalKeyWidth))
                        DsText(field.value, Ds.body, Ds.text, Modifier.weight(1f))
                    }
                    DsRule()
                }
            }
            if (!body.isNullOrEmpty()) DsText(body, Ds.body.copy(lineHeight = ApprovalBodyLine), Ds.text)
            if (!attachment.isNullOrEmpty()) {
                Row(
                    Modifier.fillMaxWidth().clip(DsShapes.lg).border(Hairline, Ds.border, DsShapes.lg).padding(horizontal = ApprovalAttachPadX, vertical = ApprovalAttachPadY),
                    horizontalArrangement = Arrangement.spacedBy(ApprovalAttachGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.Image, ApprovalAttachGlyph, Ds.text2)
                    DsText(attachment, Ds.ui.copy(fontFamily = Ds.mono.fontFamily), Ds.text2, Modifier.weight(1f), singleLine = true)
                }
            }
            PhonePenButton(approveLabel, onApprove, icon = Lucide.Send, enabled = !busy)
        }
    }
}

// Connect

/** Who signs the person in for a service: Google or GitHub start it from the sheet; any other app opens Connections. */
enum class PhoneConnectProvider { Google, GitHub, Other }

private fun serviceGlyph(service: String?): NomiGlyph = when (service) {
    "calendar" -> Lucide.Calendar
    "gmail" -> Lucide.Mail
    "drive" -> Lucide.HardDrive
    "docs" -> Lucide.FileText
    "sheets" -> Lucide.Table
    else -> Lucide.Plug
}

/**
 * Crew, memory & connections, step 5: a crew member needs an app the person hasn't connected. The sheet names the app and who needs it,
 * says what access means, and starts the connection itself ([onConnect] gets the Google services asked for and the chat to [resume]; any
 * other app calls [onOpenConnections]). The person can answer instead: that closes the sheet ([onClose]) and calls [onAnswer].
 */
@Composable
fun PhoneConnectSheet(
    open: Boolean,
    agent: Crew,
    agentName: String,
    service: String,
    provider: PhoneConnectProvider,
    services: List<String>,
    resume: String,
    onAnswer: () -> Unit,
    onConnect: (services: List<String>, resume: String) -> Unit,
    onOpenConnections: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val title = if (provider == PhoneConnectProvider.Google) "Connect Google $service" else "Connect $service"
    DsBottomSheet(open, onClose, title, modifier, subtitle = "$agentName needs it to answer you") {
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(ConnectGap)) {
            Row(horizontalArrangement = Arrangement.spacedBy(ConnectLeadGap), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(ConnectTile).clip(DsShapes.lg).background(agent.tint), contentAlignment = Alignment.Center) {
                    DsIcon(serviceGlyph(services.firstOrNull()), ConnectTileGlyph, agent.ink)
                }
                DsText("You can disconnect any time.", Ds.body.copy(lineHeight = ConnectLeadLine), Ds.text, Modifier.weight(1f))
            }
            ConnectLine(Lucide.Eye, Ds.text2, "Only what this request needs is read")
            ConnectLine(Lucide.ShieldCheck, Ds.accent, "Nothing is created or changed without asking")
            ConnectLine(Lucide.Unplug, Ds.text2, "Disconnect in You › Connections")
            when (provider) {
                PhoneConnectProvider.Other -> PhonePenButton("Open Connections", onOpenConnections, icon = Lucide.ArrowUpRight)
                else -> PhonePenButton(
                    if (provider == PhoneConnectProvider.Google) "Connect with Google" else "Connect with GitHub",
                    { onConnect(services, resume) }, icon = Lucide.ArrowUpRight,
                )
            }
            PhonePenButton("I’ll tell $agentName myself", { onClose(); onAnswer() }, secondary = true)
        }
    }
}

@Composable
private fun ConnectLine(icon: NomiGlyph, tint: Color, text: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(ConnectLineGap), verticalAlignment = Alignment.CenterVertically) {
        DsIcon(icon, ConnectLineGlyph, tint)
        DsText(text, Ds.body, Ds.text2)
    }
}

// Dislike

/** The phone's reasons, in the pen's order; the desktop also offers "Unsafe or harmful", which the phone's sheet doesn't draw. */
private val PhoneReasons = listOf(
    DislikeReason.Inaccurate, DislikeReason.WrongCrew, DislikeReason.Ignored, DislikeReason.TooLong, DislikeReason.Outdated, DislikeReason.Other,
)

/**
 * Like & dislike → Dislike sheet: what went wrong as round chips (any number; a chosen one filled with text and checked), a note, "Include
 * the whole chat" (off: only this reply and the note, masked), and Send feedback across the width in accent. The sheet starts over each
 * time it opens.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PhoneDislikeSheet(
    open: Boolean,
    onSend: (reasons: List<DislikeReason>, note: String, includeChat: Boolean) -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val reasons = remember(open) { mutableStateListOf<DislikeReason>() }
    var note by remember(open) { mutableStateOf("") }
    var includeChat by remember(open) { mutableStateOf(false) }
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    DsBottomSheet(open, onClose, DISLIKE_TITLE, modifier, subtitle = DISLIKE_PICK_ANY) {
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(DislikeGap)) {
            FlowRow(
                Modifier.semantics { contentDescription = DISLIKE_TITLE },
                horizontalArrangement = Arrangement.spacedBy(DislikeChipGap),
                verticalArrangement = Arrangement.spacedBy(DislikeChipGap),
            ) {
                PhoneReasons.forEach { reason ->
                    val chosen = reason in reasons
                    DislikeChip(reason.label, chosen) { if (chosen) reasons.remove(reason) else reasons.add(reason) }
                }
            }
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(DislikeNoteHeight)
                    .dsFocusRing(focused, DsShapes.lg, Ds.focus, FieldRing)
                    .clip(DsShapes.lg)
                    .background(Ds.bg)
                    .border(Hairline, if (focused) Ds.accent else Ds.borderStrong, DsShapes.lg)
                    .padding(DislikeNotePad),
            ) {
                DsBareField(
                    note, { note = it }, NOTE_PLACEHOLDER, Ds.phone, Modifier.fillMaxWidth().semantics { contentDescription = NOTE_LABEL },
                    singleLine = false, interaction = interaction,
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(DislikeRowGap), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(DislikeRowLines)) {
                    DsText(INCLUDE_CHAT, Ds.body, Ds.text)
                    DsText(INCLUDE_CHAT_HELP, Ds.ui, Ds.text3)
                }
                DsHitArea { DsToggle(INCLUDE_CHAT, includeChat, { includeChat = it }) }
            }
            PhonePenButton(SEND_FEEDBACK, { onSend(reasons.toList(), note.trim(), includeChat); onClose() })
        }
    }
}

@Composable
private fun DislikeChip(label: String, chosen: Boolean, onToggle: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .height(targetHeight(DislikeChipHeight))
            .dsFocusRing(focused, DsShapes.full, Ds.focus, SheetRing, SheetRing)
            .clip(DsShapes.full)
            .then(if (chosen) Modifier.background(Ds.text) else Modifier.border(Hairline, Ds.borderStrong, DsShapes.full))
            .onFocusChanged { focused = it.isFocused }
            .toggleable(chosen, null, indication = null, role = Role.Button) { onToggle() }
            .padding(horizontal = DislikeChipPad),
        horizontalArrangement = Arrangement.spacedBy(DislikeChipInner),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (chosen) DsIcon(Lucide.Check, DislikeChipGlyph, Ds.bg)
        DsText(label, Ds.body, if (chosen) Ds.bg else Ds.text2)
    }
}

// Form

/** What a field of a crew-filled form takes. */
enum class PhoneFormFieldType { Text, Textarea, Number, Date, Time, Select, Multiselect, Checkbox }

/** One field of a form the crew filled in from the chat (the backend's form view). */
data class PhoneFormField(
    val key: String,
    val label: String,
    val type: PhoneFormFieldType,
    val required: Boolean,
    val options: List<String> = emptyList(),
    val placeholder: String = "",
)

/** The values by field key: a `String`, or a `Boolean` for a checkbox. */
typealias PhoneFormValues = Map<String, Any>

private val DatePattern = Regex("""\d{4}-\d{2}-\d{2}""")

/**
 * Plan → approve → act, step 3: a form the crew prefilled from the chat, opened in a sheet named after it. Fields 14 apart at the phone's 16:
 * text, number, date and time as typed text (dates and times in mono), a few options as the pen's segment, more as a menu. A date that has
 * passed says so under its field and Save waits until it's fixed, as it waits for every required field. Cancel and Save (its check after the
 * label). [values] is where it starts; the sheet starts over each time it opens.
 */
@Composable
fun PhoneFormSheet(
    open: Boolean,
    title: String,
    fields: List<PhoneFormField>,
    onSubmit: (PhoneFormValues) -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    values: PhoneFormValues = emptyMap(),
    today: String? = null,
    submitLabel: String? = null,
) {
    var current by remember(open) { mutableStateOf(values) }
    fun text(key: String) = current[key] as? String ?: ""
    fun passed(field: PhoneFormField) =
        field.type == PhoneFormFieldType.Date && today != null && DatePattern.matches(text(field.key)) && text(field.key) < today
    val missing = fields.any { it.required && it.type != PhoneFormFieldType.Checkbox && text(it.key).isBlank() }
    val blocked = missing || fields.any(::passed)
    fun set(key: String, value: Any) {
        current = current + (key to value)
    }
    fun submit() {
        if (!blocked) onSubmit(current)
    }
    val first = remember { FocusRequester() }
    val firstTyped = fields.indexOfFirst { it.type in TYPED }
    DsBottomSheet(open, onClose, title, modifier, subtitle) {
        LaunchedEffect(Unit) { if (firstTyped >= 0) runCatching { first.requestFocus() } }
        Column(Sheet.padding(top = FormTop), verticalArrangement = Arrangement.spacedBy(FormGap)) {
            fields.forEachIndexed { index, field ->
                val error = if (passed(field)) PAST_DATE else null
                when {
                    field.type == PhoneFormFieldType.Checkbox -> FormCheckbox(field.label, current[field.key] == true) { set(field.key, it) }
                    field.type == PhoneFormFieldType.Select && field.options.size in 2..SEGMENT_MAX -> Column(verticalArrangement = Arrangement.spacedBy(FormLabelGap)) {
                        DsText(field.label, Ds.title, Ds.text)
                        PhoneSegments(field.label, field.options.map { it to it }, text(field.key)) { set(field.key, it) }
                    }
                    else -> FormField(field, text(field.key), error, if (index == firstTyped) Modifier.focusRequester(first) else Modifier, { set(field.key, it) }, ::submit)
                }
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(FooterGap)) {
                PhonePenButton(CANCEL, onClose, Modifier.weight(1f), secondary = true)
                PhonePenButton(submitLabel ?: SAVE, ::submit, Modifier.weight(1f), icon = Lucide.Check, enabled = !blocked)
            }
        }
    }
}

private val TYPED = setOf(PhoneFormFieldType.Text, PhoneFormFieldType.Textarea, PhoneFormFieldType.Number, PhoneFormFieldType.Date, PhoneFormFieldType.Time)

@Composable
private fun FormCheckbox(label: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = targetHeight(0.dp))
            .dsFocusRing(focused, DsShapes.xs, Ds.focus, SheetRing, SheetRing)
            .onFocusChanged { focused = it.isFocused }
            .toggleable(checked, null, indication = null, role = Role.Checkbox, onValueChange = onChange),
        horizontalArrangement = Arrangement.spacedBy(FormCheckGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(FormCheckBox)
                .clip(DsShapes.xs)
                .background(if (checked) Ds.accent else Ds.surface)
                .then(if (checked) Modifier else Modifier.border(Hairline, Ds.borderStrong, DsShapes.xs)),
            contentAlignment = Alignment.Center,
        ) { if (checked) DsIcon(Lucide.Check, FormCheckGlyph, Ds.accentInk) }
        DsText(label, Ds.phone, Ds.text)
    }
}

/** A label over a 44 field: typed text (mono for a date or time), or a menu for a long list of options; an error swaps the stroke to danger and says why below. */
@Composable
private fun FormField(field: PhoneFormField, value: String, error: String?, modifier: Modifier, onChange: (String) -> Unit, onEnter: () -> Unit) {
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val menu = field.type == PhoneFormFieldType.Select || field.type == PhoneFormFieldType.Multiselect
    val frame = Modifier
        .fillMaxWidth()
        .height(FormFieldHeight)
        .dsFocusRing(focused, DsShapes.sm, Ds.focus, FieldRing)
        .clip(DsShapes.sm)
        .background(Ds.surface)
        .border(Hairline, if (error != null) Ds.danger else if (focused) Ds.accent else Ds.borderStrong, DsShapes.sm)
        .padding(horizontal = FormFieldPad)
    Column(verticalArrangement = Arrangement.spacedBy(FormLabelGap)) {
        DsText(field.label, Ds.title, Ds.text)
        if (menu) {
            DsMenu(
                items = field.options.map { option -> MenuEntry.Item(option, icon = if (option == value) Lucide.Check else null) { onChange(option) } },
                trigger = { open, _ ->
                    Row(
                        frame.clickable(role = Role.DropdownList, onClick = open).semantics { contentDescription = field.label },
                        horizontalArrangement = Arrangement.spacedBy(FormFieldGap),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsText(value, Ds.phone, Ds.text, Modifier.weight(1f), singleLine = true)
                        DsIcon(Lucide.ChevronDown, FormChevron, Ds.text3)
                    }
                },
            )
        } else {
            val timed = field.type == PhoneFormFieldType.Date || field.type == PhoneFormFieldType.Time
            Row(frame, horizontalArrangement = Arrangement.spacedBy(FormFieldGap), verticalAlignment = Alignment.CenterVertically) {
                DsBareField(
                    value, onChange, field.placeholder, if (timed) Ds.phone.copy(fontFamily = Ds.mono.fontFamily) else Ds.phone,
                    modifier
                        .weight(1f)
                        .semantics {
                            contentDescription = field.label
                            if (error != null) error(error)
                        }
                        .onPreviewKeyEvent { event ->
                            val enter = event.key == Key.Enter || event.key == Key.NumPadEnter
                            if (event.type == KeyEventType.KeyDown && enter) { onEnter(); true } else false
                        },
                    keyboard = if (field.type == PhoneFormFieldType.Number) KeyboardType.Number else KeyboardType.Text,
                    interaction = interaction,
                )
                if (error != null) DsIcon(Lucide.Alert, FormErrorGlyph, Ds.danger)
            }
        }
        if (error != null) DsText(error, Ds.caption, Ds.danger, Modifier.semantics { liveRegion = LiveRegionMode.Assertive })
    }
}

/** The pen's segment on a phone: [options] as (value, label) in a 10-round surface-2 track, the chosen half on bg at 600, each 34 tall with a 44 target on a finger. */
@Composable
private fun PhoneSegments(label: String, options: List<Pair<String, String>>, selected: String, onSelect: (String) -> Unit) {
    DsHitArea {
        Row(
            Modifier
                .fillMaxWidth()
                .clip(DsShapes.md)
                .background(Ds.surface2)
                .selectableGroup()
                .semantics { contentDescription = label }
                .padding(SegmentsPad),
            horizontalArrangement = Arrangement.spacedBy(SegmentsPad),
        ) {
            options.forEach { (value, text) ->
                val checked = value == selected
                var focused by remember { mutableStateOf(false) }
                Box(
                    Modifier
                        .weight(1f)
                        .height(SegmentHeight)
                        .dsFocusRing(focused, DsShapes.inner, Ds.focus, SheetRing, SegmentRing)
                        .clip(DsShapes.inner)
                        .background(if (checked) Ds.bg else Color.Transparent)
                        .onFocusChanged { focused = it.isFocused }
                        .selectable(checked, null, indication = null, role = Role.RadioButton) { onSelect(value) },
                    contentAlignment = Alignment.Center,
                ) { DsText(text, Ds.phoneSm, if (checked) Ds.text else Ds.text2, weight = if (checked) FontWeight.SemiBold else null, singleLine = true) }
            }
        }
    }
}

// Move

/**
 * Manage chat & long threads, step 3: moving a chat into a project on a phone. A 40-high search, the projects as 54-high rows (folder, the
 * name in mono, its workspace), the chosen one filled with the accent check, the note saying who gains access, and Move chat at the foot.
 * [current] is the project the chat is already in; the sheet starts over each time it opens.
 */
@Composable
fun PhoneMoveSheet(
    open: Boolean,
    projects: List<MoveProject>,
    onMove: (String) -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    current: String? = null,
) {
    var query by remember(open) { mutableStateOf("") }
    var chosen by remember(open) { mutableStateOf(current) }
    val shown = projects.filter { it.name.lowercase().contains(query.trim().lowercase()) }
    val target = projects.firstOrNull { it.id == chosen }
    val canMove = target != null && target.id != current
    DsBottomSheet(open, onClose, MOVE_TITLE, modifier) {
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(MoveGap)) {
            Row(
                Modifier
                    .testTag(PHONE_MOVE_SEARCH_TAG)
                    .fillMaxWidth()
                    .height(MoveSearchHeight)
                    .clip(DsShapes.lg)
                    .background(Ds.surface2)
                    .padding(horizontal = MoveSearchPad),
                horizontalArrangement = Arrangement.spacedBy(MoveSearchGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Search, MoveSearchGlyph, Ds.text3)
                DsBareField(query, { query = it }, MOVE_SEARCH, Ds.phone, Modifier.weight(1f).semantics { contentDescription = MOVE_SEARCH })
            }
            Column(Modifier.selectableGroup().semantics { contentDescription = MOVE_TITLE }, verticalArrangement = Arrangement.spacedBy(MoveGap)) {
                shown.forEach { project -> MoveRow(project, project.id == chosen) { chosen = project.id } }
                if (shown.isEmpty()) DsText(MOVE_NONE, Ds.ui, Ds.text3, Modifier.padding(horizontal = MoveNoneX, vertical = MoveNoneY))
            }
            if (target?.shared != null) {
                Row(Modifier.padding(start = MoveNoneX, end = MoveNoneX, top = MoveNoteTop, bottom = MoveNoteBottom), horizontalArrangement = Arrangement.spacedBy(MoveNoteGap)) {
                    DsIcon(Lucide.Users, MoveNoteGlyph, Ds.text3, Modifier.padding(top = MoveNoteGlyphTop))
                    DsText("${target.shared} members will see this chat. Memory and money records stay personal.", Ds.ui, Ds.text3, Modifier.weight(1f))
                }
            }
            PhonePenButton(MOVE_CONFIRM, { target?.let { onClose(); onMove(it.id) } }, icon = Lucide.FolderInput, enabled = canMove)
        }
    }
}

@Composable
private fun MoveRow(project: MoveProject, picked: Boolean, onPick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .fillMaxWidth()
            .height(targetHeight(MoveRowHeight))
            .dsFocusRing(focused, DsShapes.lg, Ds.focus, SheetRing, SheetRing)
            .clip(DsShapes.lg)
            .then(if (picked) Modifier.background(Ds.surface2) else Modifier)
            .onFocusChanged { focused = it.isFocused }
            .selectable(picked, null, indication = null, role = Role.RadioButton, onClick = onPick)
            .padding(horizontal = MoveSearchPad),
        horizontalArrangement = Arrangement.spacedBy(MoveRowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.Folder, MoveRowGlyph, Ds.text2)
        Column(Modifier.weight(1f)) {
            DsText(project.name, Ds.phoneSm.copy(fontFamily = Ds.mono.fontFamily), Ds.text, singleLine = true)
            DsText(project.workspace, Ds.caption, Ds.text3, singleLine = true)
        }
        if (picked) DsIcon(Lucide.Check, MoveRowGlyph, Ds.accent)
    }
}

// Run

/** One way to run a plan. */
data class PhoneRunOption(val title: String, val detail: String? = null, val recommended: Boolean = false)

/**
 * Clarify → plan, step 7: how a plan should run, in a sheet. "Run this plan?" with its steps and who does them ([subtitle]), the ways to run
 * it as option rows 8 apart (the recommended one first, picked to start), then Not now (the bar stays) and Run plan, which gives the index chosen.
 */
@Composable
fun PhoneRunSheet(
    open: Boolean,
    subtitle: String,
    options: List<PhoneRunOption>,
    onRun: (Int) -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val start = options.indexOfFirst { it.recommended }.coerceAtLeast(0)
    var chosen by remember(open, options) { mutableStateOf(start) }
    DsBottomSheet(open, onClose, RUN_TITLE, modifier, subtitle) {
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(RunGap)) {
            Column(Modifier.selectableGroup().semantics { contentDescription = RUN_TITLE }, verticalArrangement = Arrangement.spacedBy(RunGap)) {
                options.forEachIndexed { index, option ->
                    PhoneChoice(option.title, chosen == index, { chosen = index }, key = index + 1, detail = option.detail, recommended = option.recommended)
                }
            }
            Row(Modifier.fillMaxWidth().padding(top = RunFooterTop), horizontalArrangement = Arrangement.spacedBy(FooterGap)) {
                PhonePenButton(RUN_NOT_NOW, onClose, Modifier.weight(1f), secondary = true)
                PhonePenButton(RUN_RUN, { onRun(chosen) }, Modifier.weight(1f), icon = Lucide.Play)
            }
        }
    }
}

// Share

/** The characters JavaScript's `encodeURIComponent` leaves alone. */
private const val URI_UNRESERVED = "-_.!~*'()"
private const val HEX = "0123456789ABCDEF"
private const val BYTE_MASK = 0xFF
private const val ASCII_LIMIT = 0x80
private const val NIBBLE_SHIFT = 4
private const val NIBBLE_MASK = 0xF

/** The web's `encodeURIComponent`: UTF-8 percent-encoding of everything but letters, digits and `-_.!~*'()`. */
internal fun encodeUriComponent(value: String): String = buildString {
    for (byte in value.encodeToByteArray()) {
        val code = byte.toInt() and BYTE_MASK
        val char = code.toChar()
        if (code < ASCII_LIMIT && (char.isLetterOrDigit() || char in URI_UNRESERVED)) append(char)
        else append('%').append(HEX[code shr NIBBLE_SHIFT]).append(HEX[code and NIBBLE_MASK])
    }
}

/**
 * Share & delete → Share sheet: a read-only link from a phone. What to share (This reply · Whole chat), what the link shows (the excerpt,
 * masked while Hide amounts and names is on), the two switches, then where to send it: tiles for Copy link (accent), WhatsApp, Telegram and
 * Mail, and More (the phone's own share) when [onMore] is given. When it expires sits at the foot in mono, in lower case; tapping it changes
 * it when [onExpiry] is given.
 */
@Composable
fun PhoneShareSheet(
    open: Boolean,
    excerpt: String,
    chatMessages: Int,
    url: String,
    expiry: String,
    settings: ShareSettings,
    onChange: (ShareSettings) -> Unit,
    onCopy: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    onExpiry: (() -> Unit)? = null,
    onMore: (() -> Unit)? = null,
) {
    val uri = LocalUriHandler.current
    val link = encodeUriComponent(url)
    DsBottomSheet(open, onClose, SHARE_TITLE, modifier, subtitle = SHARE_READ_ONLY) {
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(ShareGap)) {
            PhoneSegments(
                SHARE_SCOPE,
                listOf(ShareScope.Reply.name to SHARE_REPLY, ShareScope.Chat.name to "$SHARE_CHAT · $chatMessages"),
                settings.scope.name,
            ) { onChange(settings.copy(scope = ShareScope.valueOf(it))) }
            BasicText(
                excerpt,
                Modifier.fillMaxWidth().clip(DsShapes.lg).background(Ds.bg).border(Hairline, Ds.border, DsShapes.lg).padding(ShareExcerptPad),
                style = Ds.phoneSm.copy(color = Ds.text2, lineHeight = ShareExcerptLine),
                maxLines = SHARE_EXCERPT_LINES,
                overflow = TextOverflow.Ellipsis,
            )
            ShareSwitch(SHARE_MASK, SHARE_MASK_HELP, settings.mask) { onChange(settings.copy(mask = it)) }
            ShareSwitch(SHARE_ANYONE, SHARE_ANYONE_HELP, settings.anyone) { onChange(settings.copy(anyone = it)) }
            Row(Modifier.padding(top = ShareTargetsTop), horizontalArrangement = Arrangement.spacedBy(ShareTargetsGap)) {
                ShareTarget(SHARE_COPY, Lucide.Link, accent = true, onClick = onCopy)
                ShareTarget("WhatsApp", Lucide.MessageCircle) { uri.openUri("https://wa.me/?text=$link") }
                ShareTarget("Telegram", Lucide.Send) { uri.openUri("https://t.me/share/url?url=$link") }
                ShareTarget(SHARE_MAIL, Lucide.Mail) { uri.openUri("mailto:?body=$link") }
                if (onMore != null) ShareTarget(MORE, Lucide.Ellipsis, onClick = onMore)
            }
            val foot = Ds.label.copy(color = Ds.text3)
            if (onExpiry != null) {
                Box(Modifier.heightIn(min = targetHeight(0.dp)).clickable(role = Role.Button, onClick = onExpiry), contentAlignment = Alignment.CenterStart) {
                    BasicText(expiry.lowercase(), style = foot)
                }
            } else BasicText(expiry.lowercase(), style = foot)
        }
    }
}

@Composable
private fun ShareSwitch(title: String, help: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(ShareRowGap), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(ShareRowLines)) {
            DsText(title, Ds.body, Ds.text)
            DsText(help, Ds.ui, Ds.text3)
        }
        DsHitArea { DsToggle(title, checked, onChange) }
    }
}

/** Where to send the link: a 52 round tile (accent for Copy link) over its name, 65 wide. */
@Composable
private fun ShareTarget(label: String, icon: NomiGlyph, accent: Boolean = false, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Column(
        Modifier
            .width(ShareTargetWidth)
            .dsFocusRing(focused, DsShapes.xl2, Ds.focus, SheetRing, SheetRing)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ShareTargetGap),
    ) {
        Box(Modifier.size(ShareTargetTile).clip(DsShapes.xl2).background(if (accent) Ds.accent else Ds.surface2), contentAlignment = Alignment.Center) {
            DsIcon(icon, ShareTargetGlyph, if (accent) Ds.accentInk else Ds.text)
        }
        DsText(label, Ds.label, Ds.text2)
    }
}

// Signed out

/**
 * Errors & recovery, scenario 7 step 1: the sign-in ran out mid-chat. A sheet that can't be dismissed (no close, no Escape, no tap outside:
 * there's nothing to go back to): the grabber and "You've been signed out", what happened, the [draft] that's kept on this phone, and Sign in
 * again, which takes the focus and calls [onSignIn].
 */
@Composable
fun PhoneSignedOutSheet(open: Boolean, onSignIn: () -> Unit, modifier: Modifier = Modifier, draft: String? = null) {
    val focus = remember { FocusRequester() }
    DsBottomSheet(
        open, {}, SIGNED_OUT_TITLE, modifier,
        header = {
            Column(Modifier.fillMaxWidth()) {
                Box(Modifier.fillMaxWidth().height(GrabberRow), contentAlignment = Alignment.Center) {
                    Box(Modifier.width(GrabberWidth).height(GrabberHeight).clip(DsShapes.full).background(Ds.borderStrong))
                }
                DsText(
                    SIGNED_OUT_TITLE, Ds.phoneTitle, Ds.text,
                    Modifier.padding(start = BodySide, end = BodySide, top = SignedOutTitleTop, bottom = SignedOutTitleBottom).semantics { heading() },
                )
            }
        },
    ) {
        LaunchedEffect(Unit) { runCatching { focus.requestFocus() } }
        Column(Sheet, verticalArrangement = Arrangement.spacedBy(SignedOutGap)) {
            DsText(SIGNED_OUT_BODY, Ds.body.copy(lineHeight = SignedOutBodyLine), Ds.text2)
            if (!draft.isNullOrEmpty()) {
                Row(
                    Modifier.fillMaxWidth().clip(DsShapes.lg).background(Ds.bg).border(Hairline, Ds.border, DsShapes.lg).padding(horizontal = DraftPadX, vertical = DraftPadY),
                    horizontalArrangement = Arrangement.spacedBy(DraftGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.FilePenLine, DraftGlyph, Ds.text3)
                    DsText(draft, Ds.phoneSm, Ds.text2, Modifier.weight(1f), singleLine = true)
                    DsText(KEPT, Ds.label, Ds.text3)
                }
            }
            PhonePenButton(SIGN_IN_AGAIN, onSignIn, Modifier.focusRequester(focus))
        }
    }
}

// Web messages/en.json.
private const val CANCEL = "Cancel"
private const val SAVE = "Save"
private const val PAST_DATE = "That date has passed."
private const val DISLIKE_TITLE = "What went wrong?"
private const val DISLIKE_PICK_ANY = "Pick any that apply"
private const val NOTE_LABEL = "What should it have said?"
private const val NOTE_PLACEHOLDER = "What should it have said? (optional)"
private const val INCLUDE_CHAT = "Include the whole chat"
private const val INCLUDE_CHAT_HELP = "Off: only this reply and your note, masked"
private const val SEND_FEEDBACK = "Send feedback"
private const val MOVE_TITLE = "Move to a project"
private const val MOVE_SEARCH = "Search projects"
private const val MOVE_NONE = "No projects match"
private const val MOVE_CONFIRM = "Move chat"
private const val RUN_TITLE = "Run this plan?"
private const val RUN_NOT_NOW = "Not now"
private const val RUN_RUN = "Run plan"
private const val SHARE_TITLE = "Share"
private const val SHARE_READ_ONLY = "Read-only link"
private const val SHARE_SCOPE = "What to share"
private const val SHARE_REPLY = "This reply"
private const val SHARE_CHAT = "Whole chat"
private const val SHARE_MASK = "Hide amounts and names"
private const val SHARE_MASK_HELP = "Shows Rp ••• and initials"
private const val SHARE_ANYONE = "Anyone with the link"
private const val SHARE_ANYONE_HELP = "Read-only, no sign-in"
private const val SHARE_COPY = "Copy link"
private const val SHARE_MAIL = "Mail"
private const val MORE = "More"
private const val SIGNED_OUT_TITLE = "You've been signed out"
private const val SIGNED_OUT_BODY = "Your session ended, so this message wasn’t sent. It’s saved on this phone and goes out after you sign in. Running crew tasks keep going."
private const val KEPT = "kept"
private const val SIGN_IN_AGAIN = "Sign in again"

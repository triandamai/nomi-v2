package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.MascotStack
import ai.nomi.designsystem.ds.dsDisabled
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.dsShadow
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.generated.NomiPenRadius
import ai.nomi.designsystem.generated.NomiPenShadow
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_cancel
import ai.nomi.designsystem.resources.ds_continue
import ai.nomi.designsystem.resources.ds_crew_working_short
import ai.nomi.designsystem.resources.ds_cut_off
import ai.nomi.designsystem.resources.ds_not_sent
import ai.nomi.designsystem.resources.ds_queued_phone
import ai.nomi.designsystem.resources.ds_retry
import ai.nomi.designsystem.resources.ds_send
import ai.nomi.designsystem.resources.ds_start_over
import ai.nomi.designsystem.resources.ds_stop_all
import ai.nomi.designsystem.resources.ds_your_message
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import ai.nomi.designsystem.i18n.describedAs

// Flow / Mobile Chat (frontend-new `ds/thread/Phone{MessageBubble,PendingMessage,MessageEditor,CrewWorking,CutNotice,FlowBar,QuickReplies}.svelte`):
// the phone chat's inline pieces that sit in the thread or over the composer. The plan, decision, error, form and supervisor cards are in PhonePlan.kt.

const val PHONE_BUBBLE_TAG = "phone-bubble"
const val PHONE_EDITOR_TAG = "phone-editor"
const val PHONE_FLOW_BAR_TAG = "phone-flow-bar"

private val BubbleMax = 278.dp
private val PendingBubbleMax = 280.dp
private val BubbleSideInset = 14.dp
private val BubbleVertInset = 10.dp
private val BubbleLine = 22.sp
private val NoteGap = 6.dp
private val NoteInset = 4.dp
private val NoteGlyph = 12.dp
private val StackGap = 4.dp
private val ActionRing = 2.dp
private val ActionRingOffset = 1.dp

private val EditorInset = 14.dp
private val EditorVertInset = 12.dp
private val EditorGap = 10.dp
private val EditorMaxField = 192.dp
private const val EDITOR_LINES = 2
private val EditorFooterGap = 8.dp
private val EditorPillHeight = 34.dp
private val CancelPillInset = 14.dp
private val SendPillInset = 14.dp
private val SendArrow = 14.dp
private val PillGap = 6.dp
private val PillRing = 2.dp
private val PillRingOffset = 2.dp
private const val SEND_DISABLED_OPACITY = 0.5f

private val CrewRowStart = 12.dp
private val CrewRowEnd = 8.dp
private val CrewRowVert = 6.dp
private val CrewRowGap = 10.dp
private val CrewFace = 20.dp

private val CutPad = 14.dp
private val CutGap = 10.dp
private val CutTitleGap = 8.dp
private val CutGlyph = 16.dp

private val RepliesGap = 8.dp
private val ReplyHeight = 44.dp
private val ReplyInset = 15.dp

private val BarSide = 16.dp
private val BarTop = 9.dp
private val BarBottom = 10.dp
private val BarGap = 8.dp
private val BarPillHeight = 36.dp
private val BarPillInset = 14.dp
private val BarGlyph = 14.dp

private val ButtonHeight = 46.dp
private val ButtonGap = 8.dp
private val ButtonGlyph = 16.dp
private val ButtonRing = 3.dp
private val ButtonRingOffset = 0.dp

/** The pen's Mobile / Button: full width, 46 tall, 16 label, 12 corners; the icon follows the label. Secondary is the outlined one. */
@Composable
internal fun PhonePenButton(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, secondary: Boolean = false, icon: NomiGlyph? = null, enabled: Boolean = true) {
    var focused by remember { mutableStateOf(false) }
    val ink = if (secondary) Ds.text else Ds.accentInk
    Row(
        modifier
            .fillMaxWidth()
            .height(targetHeight(ButtonHeight))
            .dsFocusRing(focused, DsShapes.lg, Ds.focus, ButtonRing, ButtonRingOffset)
            .clip(DsShapes.lg)
            .background(if (secondary) Color.Transparent else Ds.accent)
            .then(if (secondary) Modifier.border(Hairline, Ds.borderStrong, DsShapes.lg) else Modifier)
            .onFocusChanged { focused = it.isFocused }
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .dsDisabled(!enabled),
        horizontalArrangement = Arrangement.spacedBy(ButtonGap, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsText(label, Ds.phone, ink, weight = FontWeight.Medium)
        if (icon != null) DsIcon(icon, ButtonGlyph, ink)
    }
}

/** A round-ended pill: [height] as drawn (a finger's 44 is the caller's), [inset] either side, outlined or in the accent. */
@Composable
private fun PhonePill(
    label: String,
    onClick: () -> Unit,
    height: Dp,
    inset: Dp,
    filled: Boolean,
    weight: FontWeight?,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    icon: NomiGlyph? = null,
    iconSize: Dp = SendArrow,
    iconFirst: Boolean = false,
) {
    var focused by remember { mutableStateOf(false) }
    val ink = if (filled) Ds.accentInk else Ds.text
    Row(
        modifier
            .height(height)
            .dsFocusRing(focused, DsShapes.full, Ds.focus, PillRing, PillRingOffset)
            .clip(DsShapes.full)
            .then(if (filled) Modifier.background(Ds.accent) else Modifier.border(Hairline, Ds.borderStrong, DsShapes.full))
            .onFocusChanged { focused = it.isFocused }
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = inset),
        horizontalArrangement = Arrangement.spacedBy(PillGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null && iconFirst) DsIcon(icon, iconSize, ink)
        DsText(label, Ds.body, ink, weight = weight)
        if (icon != null && !iconFirst) DsIcon(icon, iconSize, ink)
    }
}

/** The small text action under a message (Retry, Cancel): 13 / 500, a finger's 44 tall. */
@Composable
private fun PhoneNoteAction(label: String, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Box(
        Modifier
            .heightIn(min = targetHeight(0.dp))
            .dsFocusRing(focused, DsShapes.xs, Ds.focus, ActionRing, ActionRingOffset)
            .clip(DsShapes.xs)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) { DsText(label, Ds.ui, Ds.text, weight = FontWeight.Medium) }
}

/**
 * Your message on a phone: 16 in an 18-round bubble on the right, at most 278 wide (250 of text); if it wasn't sent it says so, with
 * a retry only when [onRetry] is given. [lifted] is the bubble held over a sheet's scrim: a border-strong stroke and the lift shadow.
 */
@Composable
fun PhoneMessageBubble(text: String, modifier: Modifier = Modifier, failed: Boolean = false, onRetry: (() -> Unit)? = null, lifted: Boolean = false) {
    Column(modifier.fillMaxWidth(), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(StackGap)) {
        Bubble(text, BubbleMax, lifted = lifted)
        if (failed) {
            Row(Modifier.padding(horizontal = NoteInset), horizontalArrangement = Arrangement.spacedBy(NoteGap), verticalAlignment = Alignment.CenterVertically) {
                NoteLine(Lucide.Alert, NOT_SENT, Ds.danger)
                if (onRetry != null) PhoneNoteAction(RETRY, onRetry)
            }
        }
    }
}

@Composable
private fun Bubble(text: String, max: Dp, lifted: Boolean = false, danger: Boolean = false) {
    val shape = RoundedCornerShape(NomiPenRadius.xl3.dp)
    Box(
        Modifier
            .testTag(PHONE_BUBBLE_TAG)
            .widthIn(max = max)
            .then(if (lifted) Modifier.dsShadow(shape, NomiPenShadow.lift) else Modifier)
            .clip(shape)
            .background(Ds.surface2)
            .then(
                when {
                    lifted -> Modifier.border(Hairline, Ds.borderStrong, shape)
                    danger -> Modifier.border(Hairline, Ds.dangerBorder, shape)
                    else -> Modifier
                },
            )
            .padding(horizontal = BubbleSideInset, vertical = BubbleVertInset),
    ) { DsText(text, Ds.phone.copy(lineHeight = BubbleLine), Ds.text) }
}

@Composable
private fun NoteLine(icon: NomiGlyph, note: String, tint: Color) {
    Row(horizontalArrangement = Arrangement.spacedBy(NoteGap), verticalAlignment = Alignment.CenterVertically) {
        DsIcon(icon, NoteGlyph, tint)
        DsText(note, Ds.label, tint)
    }
}

enum class PendingStatus { Queued, Failed, Late }
data class PendingAction(val label: String, val onClick: () -> Unit)

/**
 * Your message on a phone with what happened to it under the bubble: queued while offline, not sent with the reason in danger (the
 * bubble's stroke too), or sent late. The note is mono at 11 with a 12 icon; [action] (Cancel, Retry) is drawn only when there is one.
 */
@Composable
fun PhonePendingMessage(text: String, status: PendingStatus, note: String, modifier: Modifier = Modifier, action: PendingAction? = null) {
    val failed = status == PendingStatus.Failed
    val icon = when (status) {
        PendingStatus.Queued -> Lucide.Hourglass
        PendingStatus.Failed -> Lucide.Alert
        PendingStatus.Late -> Lucide.LogIn
    }
    Column(modifier.fillMaxWidth(), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(StackGap)) {
        Bubble(text, PendingBubbleMax, danger = failed)
        Row(Modifier.padding(horizontal = NoteInset), horizontalArrangement = Arrangement.spacedBy(NoteGap), verticalAlignment = Alignment.CenterVertically) {
            NoteLine(icon, note, if (failed) Ds.danger else Ds.text3)
            if (action != null) PhoneNoteAction(action.label, action.onClick)
        }
    }
}

/**
 * The app's pending message: one still [failed] to send reads "not sent" with Retry, one still waiting reads "queued · sends when
 * you're back" with Cancel ([onDiscard]).
 */
@Composable
fun PhonePendingMessage(text: String, failed: Boolean, onRetry: () -> Unit, onDiscard: () -> Unit, modifier: Modifier = Modifier) {
    if (failed) PhonePendingMessage(text, PendingStatus.Failed, NOT_SENT, modifier, PendingAction(RETRY, onRetry))
    else PhonePendingMessage(text, PendingStatus.Queued, QUEUED, modifier, PendingAction(CANCEL, onDiscard))
}

/**
 * Editing your message where it stood, in a box on the surface with 16 corners and an accent stroke: the text at 16; under it which
 * [version] it saves as and Cancel and Send as 34-tall pills (a finger's 44). Enter sends, Shift+Enter makes a new line, Escape cancels.
 */
@Composable
fun PhoneMessageEditor(value: String, version: String, onSave: (String) -> Unit, onCancel: () -> Unit, modifier: Modifier = Modifier) {
    var draft by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    val ready = draft.text.isNotBlank() && draft.text.trim() != value.trim()
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    fun save() {
        if (ready) onSave(draft.text.trim())
    }
    val shape = DsShapes.xl2
    Column(
        modifier
            .testTag(PHONE_EDITOR_TAG)
            .fillMaxWidth()
            .clip(shape)
            .background(Ds.surface)
            .border(Hairline, Ds.accent, shape)
            .padding(horizontal = EditorInset, vertical = EditorVertInset),
        verticalArrangement = Arrangement.spacedBy(EditorGap),
    ) {
        BasicTextField(
            value = draft,
            onValueChange = { draft = it },
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = EditorMaxField)
                .focusRequester(focus)
                .describedAs(Res.string.ds_your_message)
                .onPreviewKeyEvent { event ->
                    when {
                        event.type != KeyEventType.KeyDown -> false
                        event.key == Key.Escape -> { onCancel(); true }
                        (event.key == Key.Enter || event.key == Key.NumPadEnter) && !event.isShiftPressed && draft.composition == null -> { save(); true }
                        else -> false
                    }
                },
            textStyle = Ds.phone.copy(color = Ds.text),
            cursorBrush = SolidColor(Ds.accent),
            minLines = EDITOR_LINES,
        )
        Row(horizontalArrangement = Arrangement.spacedBy(EditorFooterGap), verticalAlignment = Alignment.CenterVertically) {
            DsText(version, Ds.label, Ds.text3, Modifier.weight(1f), singleLine = true)
            PhonePill(CANCEL, onCancel, targetHeight(EditorPillHeight), CancelPillInset, filled = false, weight = null)
            PhonePill(
                SEND, ::save, targetHeight(EditorPillHeight), SendPillInset, filled = true, weight = FontWeight.Medium,
                modifier = if (ready) Modifier else Modifier.alpha(SEND_DISABLED_OPACITY), enabled = ready, icon = Lucide.ArrowUp,
            )
        }
    }
}

/**
 * Who is working on this chat while the person may leave: the pen's crew banner with the phone's words ("3 crew working") and, when
 * [onStop] is given, Stop all.
 */
@Composable
fun PhoneCrewWorking(crew: List<Crew>, modifier: Modifier = Modifier, onStop: (() -> Unit)? = null) {
    Row(
        modifier
            .fillMaxWidth()
            .clip(DsShapes.sm)
            .border(Hairline, Ds.border, DsShapes.sm)
            .padding(start = CrewRowStart, end = CrewRowEnd, top = CrewRowVert, bottom = CrewRowVert),
        horizontalArrangement = Arrangement.spacedBy(CrewRowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        MascotStack(crew, CrewFace)
        DsText(pluralStringResource(Res.plurals.ds_crew_working_short, crew.size, crew.size), Ds.caption, Ds.text, Modifier.weight(1f).semantics { liveRegion = LiveRegionMode.Polite })
        if (onStop != null) DsButton(STOP_ALL, onStop, variant = DsButtonVariant.GhostDanger, iconStart = Lucide.Square)
    }
}

/**
 * A reply the connection cut off part-way: what was written stays above it; this says when it stopped, on the warning ground, and offers
 * Start over (when [onRestart] is given) and Continue, which finishes it in place.
 */
@Composable
fun PhoneCutNotice(seconds: Int, onContinue: () -> Unit, modifier: Modifier = Modifier, onRestart: (() -> Unit)? = null) {
    Column(
        modifier
            .semantics { liveRegion = LiveRegionMode.Polite }
            .fillMaxWidth()
            .clip(DsShapes.xl)
            .background(Ds.warningBg)
            .padding(CutPad),
        verticalArrangement = Arrangement.spacedBy(CutGap),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(CutTitleGap), verticalAlignment = Alignment.CenterVertically) {
            DsIcon(Lucide.Unplug, CutGlyph, Ds.warning)
            DsText(stringResource(Res.string.ds_cut_off, seconds), Ds.body, Ds.text, weight = FontWeight.Medium)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(ButtonGap)) {
            if (onRestart != null) PhonePenButton(START_OVER, onRestart, Modifier.weight(1f), secondary = true)
            PhonePenButton(CONTINUE, onContinue, Modifier.weight(1f))
        }
    }
}

/** What the person might say next: each a full-width pill 44 tall, 8 apart, picking one sends it. [label] names the group. */
@Composable
fun PhoneQuickReplies(replies: List<String>, onPick: (String) -> Unit, modifier: Modifier = Modifier, label: String? = null) {
    Column(
        modifier.fillMaxWidth().then(if (label != null) Modifier.semantics { contentDescription = label } else Modifier),
        verticalArrangement = Arrangement.spacedBy(RepliesGap),
    ) {
        replies.forEach { reply -> key(reply) {
            var focused by remember { mutableStateOf(false) }
            val interaction = remember { MutableInteractionSource() }
            Row(
                Modifier
                    .fillMaxWidth()
                    .height(targetHeight(ReplyHeight))
                    .dsFocusRing(focused, DsShapes.full, Ds.focus, PillRing, PillRingOffset)
                    .clip(DsShapes.full)
                    .border(Hairline, Ds.borderStrong, DsShapes.full)
                    .onFocusChanged { focused = it.isFocused }
                    .clickable(interaction, indication = null, role = Role.Button) { onPick(reply) }
                    .padding(horizontal = ReplyInset),
                verticalAlignment = Alignment.CenterVertically,
                        ) { DsText(reply, Ds.body, Ds.text) }
        } }
    }
}

/**
 * The bar that sits over the composer while something waits on the person: what waits at 14 in text-2, and the one thing to do as a mint
 * pill 36 tall (an [icon] before it where the pen draws one). The pill keeps the pen's 36 and takes a 44 target on a finger.
 */
@Composable
fun PhoneFlowBar(label: String, action: String, onClick: () -> Unit, modifier: Modifier = Modifier, icon: NomiGlyph? = null) {
    Column(modifier.testTag(PHONE_FLOW_BAR_TAG).fillMaxWidth().background(Ds.surface)) {
        DsRule()
        Row(
            Modifier.fillMaxWidth().padding(start = BarSide, end = BarSide, top = BarTop, bottom = BarBottom),
            horizontalArrangement = Arrangement.spacedBy(BarGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsText(label, Ds.phoneSm, Ds.text2, Modifier.weight(1f), singleLine = true)
            DsHitArea { PhonePill(action, onClick, BarPillHeight, BarPillInset, filled = true, weight = FontWeight.Medium, icon = icon, iconSize = BarGlyph, iconFirst = true) }
        }
    }
}

// Web messages/en.json.
private val NOT_SENT: String
    @Composable get() = stringResource(Res.string.ds_not_sent)
private val QUEUED: String
    @Composable get() = stringResource(Res.string.ds_queued_phone)
private val RETRY: String
    @Composable get() = stringResource(Res.string.ds_retry)
private val CANCEL: String
    @Composable get() = stringResource(Res.string.ds_cancel)
private val SEND: String
    @Composable get() = stringResource(Res.string.ds_send)
private val EDIT_FIELD: String
    @Composable get() = stringResource(Res.string.ds_your_message)
private val STOP_ALL: String
    @Composable get() = stringResource(Res.string.ds_stop_all)
private val START_OVER: String
    @Composable get() = stringResource(Res.string.ds_start_over)
private val CONTINUE: String
    @Composable get() = stringResource(Res.string.ds_continue)

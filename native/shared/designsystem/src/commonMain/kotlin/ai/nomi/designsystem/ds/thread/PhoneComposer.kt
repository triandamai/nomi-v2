package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.ComposerAgent
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.generated.NomiPenRadius
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.NvComposerFrame
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// Flow / Mobile Chat — Start & answer → Composer (frontend-new `ds/thread/PhoneComposer.svelte`): the phone's composer, split from the
// chat's (Composer.kt) which it shares the field, the "@" picker and the Stop guard with.

private val PhoneBarSide = 12.dp
private val PhoneBarTop = 7.dp
private val PhoneBarBottom = 8.dp
private val PhoneGap = 8.dp
private val PhoneButton = 38.dp
private val PhoneButtonGlyph = 20.dp
private val PhoneStopGlyph = 14.dp
private val PhonePillTop = 9.dp
private val PhonePillBottom = 9.dp
private val PhonePillStart = 14.dp
private val PhonePillEnd = 10.dp
private val PhonePillGap = 8.dp
private val PhoneMaxField = 128.dp
private val PhoneMicGlyph = 20.dp
private val PhonePickerInset = 12.dp
private val PhoneNoticeInset = 4.dp
private val PhoneNoticeGap = 6.dp
private val PhoneNoticeGlyph = 12.dp
private val PhoneToolsInset = 2.dp
private val PhoneToolsGap = 8.dp
private val PhoneChipHeight = 28.dp
private val PhoneChipPad = 10.dp
private val PhoneChipGap = 6.dp
private val PhoneCrewGap = 4.dp
private val PhoneChipGlyph = 12.dp
private val PhoneCrewGlyph = 13.dp
private val PhoneModelMax = 160.dp
private val PhoneFieldLine = 20.sp

private const val PILL_LINES_ONE = 1
private const val PILL_LINES_TWO = 2
private const val PILL_LINES_THREE = 3
private const val PILL_LINES_FOUR = 4

private fun pillShape(lines: Int): Shape = when {
    lines <= PILL_LINES_ONE -> DsShapes.full
    lines == PILL_LINES_TWO -> RoundedCornerShape(NomiPenRadius.xl3.dp)
    lines == PILL_LINES_THREE -> DsShapes.xl2
    lines == PILL_LINES_FOUR -> DsShapes.xl
    else -> DsShapes.lg
}

/** A phone's round 38 button: [fill] with [glyph] at 20; Stop's is the square at 14. A finger gets 44 around it. */
@Composable
private fun PhoneRound(label: String, fill: androidx.compose.ui.graphics.Color, enabled: Boolean = true, onClick: () -> Unit, content: @Composable () -> Unit) {
    Box(
        Modifier
            .size(targetHeight(PhoneButton))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label; if (!enabled) disabled() },
        contentAlignment = Alignment.BottomCenter,
    ) {
        Box(Modifier.size(PhoneButton).clip(DsShapes.full).background(fill), contentAlignment = Alignment.Center) { content() }
    }
}

/**
 * The phone's composer, on the ground over a top stroke: attach on the left, the message in a round pill (16pt so iOS doesn't zoom,
 * the mic inside it), and Send (mint) only once there is text; while a reply streams ([sending]) Stop takes its place. The pill's corners
 * come in line by line as the message grows. While the person writes, the toolbar shows under it: the model chip and "@ Crew", each
 * opening the page's sheet. "@" opens the crew picker over the composer. [notice] says what the next message is for; [fix] is the model fix
 * line; while Send is [blocked] the line says why. A control with no data behind it isn't drawn.
 */
@Composable
fun PhoneComposer(
    value: String,
    onValueChange: (String) -> Unit,
    onSend: () -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
    sending: Boolean = false,
    onStop: (() -> Unit)? = null,
    onAttach: (() -> Unit)? = null,
    onMic: (() -> Unit)? = null,
    model: String? = null,
    onModel: (() -> Unit)? = null,
    onCrew: (() -> Unit)? = null,
    mentions: List<ComposerAgent> = emptyList(),
    files: (@Composable () -> Unit)? = null,
    fix: (@Composable () -> Unit)? = null,
    attached: Boolean = false,
    blocked: String? = null,
    waiting: Boolean = false,
    notice: String? = null,
    /** Lets the screen put the caret in the field. */
    focus: FocusRequester? = null,
    clock: () -> Long = ::monotonicMillis,
    /** Wraps the message pill in the v4 aura rim (`NvComposerFrame`) and animates it while [active]. */
    aura: Boolean = false,
    active: Boolean = false,
) {
    val state = rememberComposerField(value, onValueChange, mentions)
    val guard = rememberSendGuard(clock)
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    val ready = value.isNotBlank() || attached
    val off = blocked != null || waiting
    fun send() {
        if (!ready || off || !guard.settled()) return
        guard.sent()
        keyboard?.hide()
        focusManager.clearFocus()
        onSend()
    }
    fun stop() {
        if (guard.settled()) onStop?.invoke()
    }
    var lines by remember { mutableIntStateOf(PILL_LINES_ONE) }
    val writing = state.focused || ready
    Box(modifier.fillMaxWidth()) {
        Column(Modifier.testTag(PHONE_BAR_TAG).fillMaxWidth().background(Ds.bg)) {
            DsRule()
            Column(
                Modifier.fillMaxWidth().padding(start = PhoneBarSide, end = PhoneBarSide, top = PhoneBarTop, bottom = PhoneBarBottom),
                verticalArrangement = Arrangement.spacedBy(PhoneGap),
            ) {
                files?.invoke()
                if (notice != null) {
                    Row(Modifier.padding(horizontal = PhoneNoticeInset), horizontalArrangement = Arrangement.spacedBy(PhoneNoticeGap), verticalAlignment = Alignment.CenterVertically) {
                        DsIcon(Lucide.FilePen, PhoneNoticeGlyph, Ds.text3)
                        DsText(notice, Ds.label, Ds.text3, Modifier.weight(1f), singleLine = true)
                    }
                }
                when {
                    fix != null -> fix()
                    blocked != null -> Row(Modifier.padding(horizontal = PhoneNoticeInset), horizontalArrangement = Arrangement.spacedBy(PhoneNoticeGap), verticalAlignment = Alignment.CenterVertically) {
                        DsIcon(Lucide.Alert, PhoneNoticeGlyph, Ds.danger)
                        DsText(blocked, Ds.caption, Ds.text2)
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(PhoneGap), verticalAlignment = Alignment.Bottom) {
                    if (onAttach != null) PhoneRound(ATTACH_LABEL, Ds.surface2, onClick = onAttach) { DsIcon(Lucide.Plus, PhoneButtonGlyph, Ds.text2) }
                    val shape = pillShape(lines)
                    val pill: @Composable (Modifier) -> Unit = { pillModifier ->
                        Row(
                            pillModifier
                                .testTag(PHONE_PILL_TAG)
                                .heightIn(min = PhoneButton)
                                .clip(shape)
                                .background(Ds.surface)
                                .then(if (aura) Modifier else Modifier.border(Hairline, Ds.borderStrong, shape))
                                .padding(start = PhonePillStart, end = PhonePillEnd),
                            horizontalArrangement = Arrangement.spacedBy(PhonePillGap),
                            verticalAlignment = Alignment.Bottom,
                        ) {
                            ComposerTextField(
                                state, placeholder, Ds.phone.copy(lineHeight = PhoneFieldLine),
                                Modifier.weight(1f).heightIn(max = PhoneMaxField).padding(top = PhonePillTop, bottom = PhonePillBottom).then(if (focus != null) Modifier.focusRequester(focus) else Modifier),
                                onKey = { event ->
                                    if (event.type == KeyEventType.KeyDown && event.key.isEnter() && !event.isShiftPressed) { send(); true } else false
                                },
                                onLines = { lines = it },
                            )
                            if (onMic != null) {
                                Box(
                                    Modifier.size(targetHeight(PhoneMicGlyph + PhonePillTop + PhonePillBottom)).clickable(role = Role.Button, onClick = onMic).semantics { contentDescription = RECORD_LABEL },
                                    contentAlignment = Alignment.Center,
                                ) { DsIcon(Lucide.Mic, PhoneMicGlyph, Ds.text2) }
                            }
                        }
                    }
                    if (aura) {
                        NvComposerFrame(
                            focused = state.focused,
                            active = active || sending,
                            shape = shape,
                            modifier = Modifier.weight(1f),
                        ) {
                            pill(Modifier.fillMaxWidth())
                        }
                    } else {
                        pill(Modifier.weight(1f))
                    }
                    when {
                        sending && onStop != null -> PhoneRound(STOP_LABEL, Ds.text, onClick = ::stop) { DsIcon(Lucide.Square, PhoneStopGlyph, Ds.bg) }
                        off -> PhoneRound(SEND_LABEL, Ds.surface2, enabled = false, onClick = {}) { DsIcon(Lucide.ArrowUp, PhoneButtonGlyph, Ds.text3) }
                        ready -> PhoneRound(SEND_LABEL, Ds.accent, onClick = ::send) { DsIcon(Lucide.ArrowUp, PhoneButtonGlyph, Ds.accentInk) }
                    }
                }
                if ((writing || aura) && ((onModel != null && model != null) || onCrew != null)) {
                    Row(Modifier.padding(horizontal = PhoneToolsInset), horizontalArrangement = Arrangement.spacedBy(PhoneToolsGap), verticalAlignment = Alignment.CenterVertically) {
                        if (onModel != null && model != null) {
                            PhoneChip("Model: $model", onModel) {
                                DsIcon(Lucide.Cpu, PhoneChipGlyph, Ds.text2)
                                DsText(model, Ds.label, Ds.text2, Modifier.widthIn(max = PhoneModelMax), singleLine = true)
                                DsIcon(Lucide.ChevronDown, PhoneChipGlyph, Ds.text3)
                            }
                        }
                        if (onCrew != null) {
                            PhoneChip(CREW_LABEL, onCrew, gap = PhoneCrewGap) {
                                DsIcon(Lucide.AtSign, PhoneCrewGlyph, Ds.text2)
                                DsText(CREW_LABEL, Ds.ui, Ds.text2)
                            }
                        }
                    }
                }
            }
        }
        MentionPopup(state, above = true, startInset = PhonePickerInset)
    }
}

/** A toolbar chip: 28 tall in the pen, a finger's 44 around it; it keeps focus in the field. */
@Composable
private fun PhoneChip(label: String, onClick: () -> Unit, gap: Dp = PhoneChipGap, content: @Composable () -> Unit) {
    Box(
        Modifier
            .height(targetHeight(PhoneChipHeight))
            .focusProperties { canFocus = false }
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) {
        Row(
            Modifier.height(PhoneChipHeight).clip(DsShapes.full).background(Ds.surface2).padding(horizontal = PhoneChipPad),
            horizontalArrangement = Arrangement.spacedBy(gap),
            verticalAlignment = Alignment.CenterVertically,
        ) { content() }
    }
}


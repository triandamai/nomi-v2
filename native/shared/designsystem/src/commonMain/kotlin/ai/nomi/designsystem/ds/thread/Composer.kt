package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.ChipKind
import ai.nomi.designsystem.ds.ComposerAgent
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsChip
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsMenu
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.KeyHint
import ai.nomi.designsystem.ds.KeyHintItem
import ai.nomi.designsystem.ds.MenuEntry
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.SectionLabel
import ai.nomi.designsystem.ds.chat.ChatAction
import ai.nomi.designsystem.ds.chat.ChatMenu
import ai.nomi.designsystem.ds.chat.MentionOption
import ai.nomi.designsystem.ds.chat.MentionPicker
import ai.nomi.designsystem.ds.chat.RenameField
import ai.nomi.designsystem.ds.chat.StopHint
import ai.nomi.designsystem.ds.chat.nextOption
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.generated.NomiPenRadius
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isMetaPressed
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import kotlin.time.TimeSource

// Flow / Chat — Ask → think → answer (ENb07), Flow / Mobile Chat — Start & answer, and Manage chat & long threads (J3ks0): where a message
// is written, and a chat's own top bars (frontend-new `ds/thread`). Sizes are the web's, in dp; the web's CSS border is a stroke that takes
// 1 off each side, so it is added to the padding here.

private const val SETTLE_MS = 500L
private const val NEVER_SENT = Long.MIN_VALUE / 2
private const val NOMI_CREDITS = "Nomi credits"
private const val THINKING_TITLE = "Thinking"
private const val FIELD_LABEL = "Message"
private const val ATTACH_LABEL = "Attach a file"
private const val RECORD_LABEL = "Record a voice note"
private const val SEND_LABEL = "Send"
private const val STOP_LABEL = "Stop reply"
private const val BACK_LABEL = "Back"
private const val OPTIONS_LABEL = "Chat options"
private const val SHARE_LABEL = "Share whole chat"
private const val STARTERS_TITLE = "Try"
private const val CREW_LABEL = "Crew"
private const val SEND_HINT = "send"
private const val NEWLINE_HINT = "new line"
private const val MENTION_QUERY = """(^|\s)@(\w*)$"""
private const val MENTION_QUERY_GROUP = 2
private const val ENTER_SENDS_KEYS = "↵"
private const val ENTER_NEWLINE_KEYS = "⇧↵"
private const val MODIFIED_ENTER_KEYS = "⌘↵"

/** The tags tests find the composer's parts by. */
internal const val COMPOSER_TAG = "composer"
internal const val PHONE_BAR_TAG = "phone-composer"
internal const val PHONE_PILL_TAG = "phone-composer-pill"
internal const val PHONE_NAV_TAG = "phone-chat-nav"
internal const val PHONE_WHO_TAG = "phone-chat-who"

private val ComposerPadSide = 12.dp
private val ComposerPadTop = 14.dp
private val ComposerPadBottom = 10.dp
private val ComposerGap = 14.dp
private val ComposerGapRoomy = 28.dp
private val ComposerFieldInset = 4.dp
private val ComposerMaxField = 240.dp
private val ToolbarGap = 6.dp
private val PickerGap = 8.dp
private val StopSize = 30.dp
private val StopGlyph = 14.dp
private val StopHintGap = 6.dp
private val StopRing = 2.dp
private val StopRingOffset = 1.dp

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

private val TopBarGap = 12.dp
private val TopBarTitleGap = 10.dp
private val TopBarActionsGap = 4.dp

private val StartersGap = 10.dp
private val StarterPadX = 12.dp
private val StarterPadY = 10.dp
private val StarterGap = 12.dp
private val StarterMascot = 20.dp
private val StartersTwoColumns = 768.dp
private val PhoneStartersTop = 8.dp
private val PhoneStartersGap = 8.dp

private val NavHeight = 52.dp
private val NavSide = 6.dp
private val NavGap = 4.dp
private val NavTarget = 44.dp
private val NavBackGlyph = 26.dp
private val NavMenuGlyph = 22.dp
private val NavTitleGap = 2.dp
private val NavWhoGap = 5.dp
private val NavMascot = 20.dp

private const val ONE_COLUMN = 1
private const val TWO_COLUMNS = 2
private const val PILL_LINES_ONE = 1
private const val PILL_LINES_TWO = 2
private const val PILL_LINES_THREE = 3
private const val PILL_LINES_FOUR = 4

/** A model the composer's chip can offer, who pays for it named in [source]; [chosen] marks the one in use. */
data class ModelMenuOption(val key: String, val label: String, val source: String, val chosen: Boolean)

/** The models the chip offers, grouped by who pays. */
data class ModelMenuGroup(val group: String, val models: List<ModelMenuOption>)

data class ThinkingLevel(val value: String, val label: String)

/** How much the model thinks: the chip's [label] is the level in use, [value]. */
data class ThinkingChoice(val label: String, val value: String, val levels: List<ThinkingLevel>)

/** Something to ask, with who it goes to ("→ dana"): the owner's mascot, the words, the route. */
data class Starter(val agent: Crew, val label: String, val route: String)

private val Origin = TimeSource.Monotonic.markNow()
private fun monotonicMillis(): Long = Origin.elapsedNow().inWholeMilliseconds

private data class Mention(val start: Int, val query: String)
private val MentionPattern = Regex(MENTION_QUERY)

/** The "@name" being typed right before the caret, if any (`chat/mention.ts`). */
private fun findMention(text: String, caret: Int): Mention? {
    val before = text.substring(0, caret.coerceIn(0, text.length))
    val query = MentionPattern.find(before)?.groupValues?.get(MENTION_QUERY_GROUP) ?: return null
    return Mention(before.length - query.length - 1, query)
}

/**
 * The text a composer holds and the "@" being typed in it. The page owns the draft ([sync] takes it in); this keeps the caret and the
 * picker's state, which the web keeps in the textarea.
 */
@Stable
private class ComposerField(var onChange: (String) -> Unit) {
    var input by mutableStateOf(TextFieldValue())
    var focused by mutableStateOf(false)
    var mentions: List<ComposerAgent> = emptyList()
    private var closed by mutableStateOf(false)
    var active by mutableIntStateOf(0)

    private val mention: Mention? get() = if (focused && !closed && input.selection.collapsed) findMention(input.text, input.selection.start) else null
    val options: List<ComposerAgent>
        get() = mention?.let { found -> mentions.filter { it.name.startsWith(found.query, ignoreCase = true) } }.orEmpty()
    val picking: Boolean get() = options.isNotEmpty()

    fun sync(value: String) {
        if (input.text != value) input = TextFieldValue(value, TextRange(value.length))
    }

    fun change(next: TextFieldValue) {
        val moved = next.text != input.text || next.selection != input.selection
        val edited = next.text != input.text
        if (moved) {
            closed = false
            active = 0
        }
        input = next
        if (edited) onChange(next.text)
    }

    fun pick(option: ComposerAgent) {
        val found = mention ?: return
        val inserted = "@${option.name} "
        val caret = input.selection.start
        val text = input.text.substring(0, found.start) + inserted + input.text.substring(caret)
        val at = found.start + inserted.length
        closed = false
        input = TextFieldValue(text, TextRange(at))
        onChange(text)
    }

    /** The picker's keys: the arrows move, Enter or Tab pick, Escape closes. Focus stays in the field. */
    fun pickerKey(event: KeyEvent): Boolean {
        if (!picking || event.type != KeyEventType.KeyDown) return false
        return when (event.key) {
            Key.DirectionDown, Key.DirectionUp, Key.MoveHome, Key.MoveEnd -> {
                active = nextOption(active, event.key, options.size)
                true
            }
            Key.Enter, Key.NumPadEnter, Key.Tab -> {
                pick(options[active.coerceIn(options.indices)])
                true
            }
            Key.Escape -> {
                closed = true
                true
            }
            else -> false
        }
    }
}

@Composable
private fun rememberComposerField(value: String, onValueChange: (String) -> Unit, mentions: List<ComposerAgent>): ComposerField {
    val state = remember { ComposerField(onValueChange).also { it.input = TextFieldValue(value, TextRange(value.length)) } }
    state.onChange = onValueChange
    state.mentions = mentions
    state.sync(value)
    return state
}

@Composable
private fun MentionPopup(state: ComposerField, above: Boolean, startInset: Dp) {
    if (!state.picking) return
    val gap = with(LocalDensity.current) { PickerGap.roundToPx() }
    val inset = with(LocalDensity.current) { startInset.roundToPx() }
    Popup(popupPositionProvider = remember(above, gap, inset) { AnchoredPopup(above, inset, gap) }) {
        val options = state.options
        MentionPicker(
            options.map { MentionOption.CrewMember(it.crew, it.name, it.role) },
            state.active,
            { state.active = it },
            { chosen -> options.firstOrNull { it.name == (chosen as? MentionOption.CrewMember)?.name }?.let(state::pick) },
        )
    }
}

/** Over or under the field, from its start. */
private class AnchoredPopup(val above: Boolean, val inset: Int, val gap: Int) : PopupPositionProvider {
    override fun calculatePosition(anchorBounds: IntRect, windowSize: IntSize, layoutDirection: LayoutDirection, popupContentSize: IntSize): IntOffset {
        val y = if (above) anchorBounds.top - popupContentSize.height - gap else anchorBounds.bottom + gap
        val x = (anchorBounds.left + inset).coerceIn(0, maxOf(0, windowSize.width - popupContentSize.width))
        return IntOffset(x, y.coerceAtLeast(0))
    }
}

/**
 * A message's first send can be followed by a second tap on the same spot, which has become Stop: a click on Stop in the moment
 * right after sending isn't one (`SETTLE_MS`).
 */
@Stable
private class SendGuard(var clock: () -> Long) {
    private var sentAt = NEVER_SENT
    fun sent() { sentAt = clock() }
    fun settled(): Boolean = clock() - sentAt >= SETTLE_MS
}

@Composable
private fun rememberSendGuard(clock: () -> Long): SendGuard = remember { SendGuard(clock) }.also { it.clock = clock }

/** The field, the placeholder over it and the pen's caret. */
@Composable
private fun ComposerTextField(
    state: ComposerField,
    placeholder: String,
    style: androidx.compose.ui.text.TextStyle,
    modifier: Modifier,
    onKey: (KeyEvent) -> Boolean,
    onLines: (Int) -> Unit = {},
) {
    BasicTextField(
        value = state.input,
        onValueChange = state::change,
        modifier = modifier
            .onFocusChanged { state.focused = it.isFocused }
            .onPreviewKeyEvent { state.pickerKey(it) || onKey(it) }
            .semantics { contentDescription = FIELD_LABEL },
        textStyle = style.copy(color = Ds.text),
        cursorBrush = SolidColor(Ds.accent),
        onTextLayout = { onLines(it.lineCount) },
        decorationBox = { inner ->
            Box {
                if (state.input.text.isEmpty()) BasicText(placeholder, style = style.copy(color = Ds.text3), maxLines = 1)
                inner()
            }
        },
    )
}

/** The Stop that takes Send's place: Send's size on the text colour, with "Stop reply esc" over it on hover or focus. */
@Composable
private fun StopButton(onStop: () -> Unit, modifier: Modifier = Modifier) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }
    val gap = with(LocalDensity.current) { StopHintGap.roundToPx() }
    Box(modifier) {
        Box(
            Modifier
                .size(targetHeight(StopSize))
                .dsFocusRing(focused, DsShapes.sm, Ds.focus, StopRing, StopRingOffset)
                .clip(DsShapes.sm)
                .background(Ds.text)
                .onFocusChanged { focused = it.isFocused }
                .clickable(interaction, indication = null, role = Role.Button, onClick = onStop)
                .semantics { contentDescription = STOP_LABEL },
            contentAlignment = Alignment.Center,
        ) { DsIcon(Lucide.Square, StopGlyph, Ds.bg) }
        if (hovered || focused) {
            Popup(popupPositionProvider = remember(gap) { StopHintPosition(gap) }) { StopHint(onStop) }
        }
    }
}

private class StopHintPosition(val gap: Int) : PopupPositionProvider {
    override fun calculatePosition(anchorBounds: IntRect, windowSize: IntSize, layoutDirection: LayoutDirection, popupContentSize: IntSize) =
        IntOffset(anchorBounds.right - popupContentSize.width, anchorBounds.top - popupContentSize.height - gap)
}

/**
 * Where a message is written: the field over a toolbar. "@" opens the crew picker (arrows move it, Enter or Tab picks, Escape closes;
 * focus stays in the field). While the crew answers ([sending]) Send becomes Stop in the same place. A control with no data behind it
 * ([onAttach], [onMic], [model] with [onModel] or [models], [thinking], [to]) isn't drawn. With [enterSends] off, Enter makes a new
 * line and Ctrl or ⌘ + Enter sends. [attached] files let a message go without text; [blocked] keeps Send off and says why where the keys
 * were, [waiting] keeps it off silently. The page owns [value] and clears it in [onSend].
 */
@Composable
fun ChatComposer(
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
    mentions: List<ComposerAgent> = emptyList(),
    to: ComposerAgent? = null,
    onTo: ((String) -> Unit)? = null,
    models: List<ModelMenuGroup> = emptyList(),
    onPickModel: ((String) -> Unit)? = null,
    thinking: ThinkingChoice? = null,
    onThinking: ((String) -> Unit)? = null,
    hints: Boolean = false,
    enterSends: Boolean = true,
    pickerAbove: Boolean = false,
    roomy: Boolean = false,
    files: (@Composable () -> Unit)? = null,
    notice: (@Composable () -> Unit)? = null,
    attached: Boolean = false,
    blocked: String? = null,
    waiting: Boolean = false,
    clock: () -> Long = ::monotonicMillis,
) {
    val state = rememberComposerField(value, onValueChange, mentions)
    val guard = rememberSendGuard(clock)
    val canSend = (value.isNotBlank() || attached) && blocked == null && !waiting
    fun send() {
        if (!canSend) return
        guard.sent()
        onSend()
    }
    fun stop() {
        if (guard.settled()) onStop?.invoke()
    }
    val coarse = NomiTheme.coarsePointer
    Box(modifier.fillMaxWidth()) {
        Column(
            Modifier
                .testTag(COMPOSER_TAG)
                .fillMaxWidth()
                .clip(DsShapes.md)
                .background(Ds.surface)
                .border(Hairline, Ds.borderStrong, DsShapes.md)
                .padding(start = ComposerPadSide, end = ComposerPadSide, top = ComposerPadTop, bottom = ComposerPadBottom),
            verticalArrangement = Arrangement.spacedBy(if (roomy) ComposerGapRoomy else ComposerGap),
        ) {
            files?.invoke()
            ComposerTextField(
                state, placeholder, if (coarse) Ds.phone else Ds.body,
                Modifier.fillMaxWidth().heightIn(max = ComposerMaxField).padding(horizontal = ComposerFieldInset),
                onKey = { event ->
                    when {
                        event.type != KeyEventType.KeyDown || event.key != Key.Enter || event.isShiftPressed -> false
                        !enterSends && !event.isCtrlPressed && !event.isMetaPressed -> false
                        else -> { send(); true }
                    }
                },
            )
            notice?.invoke()
            Row(horizontalArrangement = Arrangement.spacedBy(ToolbarGap), verticalAlignment = Alignment.CenterVertically) {
                if (onAttach != null) DsIconButton(Lucide.Plus, ATTACH_LABEL, onAttach)
                RecipientChip(to, mentions, onTo)
                ModelChip(model, models, onModel, onPickModel)
                ThinkingChip(thinking, onThinking)
                Row(Modifier.weight(1f), horizontalArrangement = Arrangement.End, verticalAlignment = Alignment.CenterVertically) {
                    when {
                        blocked != null -> DsText(blocked, Ds.caption, Ds.text2, singleLine = true)
                        hints && !coarse -> KeyHint(
                            if (enterSends) listOf(KeyHintItem(ENTER_SENDS_KEYS, SEND_HINT), KeyHintItem(ENTER_NEWLINE_KEYS, NEWLINE_HINT))
                            else listOf(KeyHintItem(MODIFIED_ENTER_KEYS, SEND_HINT), KeyHintItem(ENTER_SENDS_KEYS, NEWLINE_HINT)),
                        )
                    }
                }
                if (onMic != null) DsIconButton(Lucide.Mic, RECORD_LABEL, onMic, variant = DsIconButtonVariant.Ghost)
                if (sending && onStop != null) StopButton(::stop)
                else DsIconButton(Lucide.ArrowUp, SEND_LABEL, ::send, variant = DsIconButtonVariant.Send, enabled = canSend)
            }
        }
        MentionPopup(state, pickerAbove, 0.dp)
    }
}

/** Who it goes to (Home's To chip): offered when there is more than one to pick from. */
@Composable
private fun RecipientChip(to: ComposerAgent?, crew: List<ComposerAgent>, onTo: ((String) -> Unit)?) {
    if (to == null || onTo == null || crew.size < 2) return
    val items = crew.map { MenuEntry.Item(it.name, if (it.name == to.name) Lucide.Check else null, onSelect = { onTo(it.name) }) }
    DsMenu(items, wide = true) { open, expanded -> DsChip(ChipKind.Agent, to.name, agent = to.crew, expanded = expanded, onClick = open) }
}

/** The chat's model: a menu of what it can use, grouped by who pays, or one tap on [onModel] for a page that picks elsewhere. */
@Composable
private fun ModelChip(model: String?, groups: List<ModelMenuGroup>, onModel: (() -> Unit)?, onPick: ((String) -> Unit)?) {
    if (model == null) return
    if (groups.isNotEmpty() && onPick != null) {
        val items = groups.flatMap { group ->
            listOf<MenuEntry>(MenuEntry.Group(group.group)) + group.models.map {
                MenuEntry.Item(it.label, if (it.chosen) Lucide.Check else if (it.source == NOMI_CREDITS) Lucide.Sparkles else Lucide.Cpu, meta = it.source, onSelect = { onPick(it.key) })
            }
        }
        DsMenu(items, wide = true) { open, expanded -> DsChip(ChipKind.Model, model, expanded = expanded, onClick = open) }
    } else if (onModel != null) {
        DsChip(ChipKind.Model, model, onClick = onModel)
    }
}

@Composable
private fun ThinkingChip(thinking: ThinkingChoice?, onThinking: ((String) -> Unit)?) {
    if (thinking == null || onThinking == null || thinking.levels.isEmpty()) return
    val items = thinking.levels.map { MenuEntry.Item(it.label, if (it.value == thinking.value) Lucide.Check else null, onSelect = { onThinking(it.value) }) }
    DsMenu(items, title = THINKING_TITLE) { open, expanded -> DsChip(ChipKind.Option, thinking.label, icon = Lucide.Lightbulb, expanded = expanded, onClick = open) }
}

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
            .focusProperties { canFocus = false }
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
    clock: () -> Long = ::monotonicMillis,
) {
    val state = rememberComposerField(value, onValueChange, mentions)
    val guard = rememberSendGuard(clock)
    val ready = value.isNotBlank() || attached
    val off = blocked != null || waiting
    fun send() {
        if (!ready || off) return
        guard.sent()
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
                    Row(
                        Modifier
                            .testTag(PHONE_PILL_TAG)
                            .weight(1f)
                            .heightIn(min = PhoneButton)
                            .clip(pillShape(lines))
                            .background(Ds.surface)
                            .border(Hairline, Ds.borderStrong, pillShape(lines))
                            .padding(start = PhonePillStart, end = PhonePillEnd, top = PhonePillTop, bottom = PhonePillBottom),
                        horizontalArrangement = Arrangement.spacedBy(PhonePillGap),
                        verticalAlignment = Alignment.Bottom,
                    ) {
                        ComposerTextField(
                            state, placeholder, Ds.phone.copy(lineHeight = PhoneFieldLine),
                            Modifier.weight(1f).heightIn(max = PhoneMaxField),
                            onKey = { event ->
                                if (event.type == KeyEventType.KeyDown && event.key == Key.Enter && !event.isShiftPressed) { send(); true } else false
                            },
                            onLines = { lines = it },
                        )
                        if (onMic != null) {
                            Box(
                                Modifier.size(PhoneMicGlyph).clickable(role = Role.Button, onClick = onMic).semantics { contentDescription = RECORD_LABEL },
                                contentAlignment = Alignment.Center,
                            ) { DsIcon(Lucide.Mic, PhoneMicGlyph, Ds.text2) }
                        }
                    }
                    when {
                        sending && onStop != null -> PhoneRound(STOP_LABEL, Ds.text, onClick = ::stop) { DsIcon(Lucide.Square, PhoneStopGlyph, Ds.bg) }
                        off -> PhoneRound(SEND_LABEL, Ds.surface2, enabled = false, onClick = {}) { DsIcon(Lucide.ArrowUp, PhoneButtonGlyph, Ds.text3) }
                        ready -> PhoneRound(SEND_LABEL, Ds.accent, onClick = ::send) { DsIcon(Lucide.ArrowUp, PhoneButtonGlyph, Ds.accentInk) }
                    }
                }
                if (writing && ((onModel != null && model != null) || onCrew != null)) {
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

/** One starter row: the owner's mascot, the words in [body], and who it goes to in mono; it lifts onto the surface on hover. */
@Composable
private fun StarterRow(item: Starter, body: androidx.compose.ui.text.TextStyle, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    Row(
        modifier
            .fillMaxWidth()
            .clip(DsShapes.sm)
            .background(if (hovered) Ds.surface else androidx.compose.ui.graphics.Color.Transparent)
            .border(Hairline, if (hovered) Ds.borderStrong else Ds.border, DsShapes.sm)
            .clickable(interaction, indication = null, role = Role.Button, onClick = onClick)
            .padding(horizontal = StarterPadX, vertical = StarterPadY),
        horizontalArrangement = Arrangement.spacedBy(StarterGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Mascot(item.agent, StarterMascot)
        DsText(item.label, body, Ds.text, Modifier.weight(1f))
        DsText(item.route, Ds.label, Ds.text3)
    }
}

/**
 * "TRY", then the starters, each routed to who owns it ("→ dana"), in two columns where there is room and one on a phone. Picking one
 * asks it ([onPick] gets its index); nothing is sent before that. Nothing without starters.
 */
@Composable
fun Starters(items: List<Starter>, onPick: (Int) -> Unit, modifier: Modifier = Modifier) {
    if (items.isEmpty()) return
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(StartersGap)) {
        SectionLabel(STARTERS_TITLE)
        BoxWithConstraints {
            val columns = if (maxWidth >= StartersTwoColumns) TWO_COLUMNS else ONE_COLUMN
            Column(verticalArrangement = Arrangement.spacedBy(StartersGap)) {
                items.withIndex().chunked(columns).forEach { row ->
                    Row(horizontalArrangement = Arrangement.spacedBy(StartersGap)) {
                        row.forEach { (index, item) -> StarterRow(item, Ds.ui, { onPick(index) }, Modifier.weight(1f)) }
                        repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                    }
                }
            }
        }
    }
}

/** The phone's starters under a new chat's line: one column, their words at 15 so a long one wraps to two lines. */
@Composable
fun PhoneStarters(items: List<Starter>, onPick: (Int) -> Unit, modifier: Modifier = Modifier) {
    if (items.isEmpty()) return
    Column(modifier.fillMaxWidth().padding(top = PhoneStartersTop), verticalArrangement = Arrangement.spacedBy(PhoneStartersGap)) {
        items.forEachIndexed { index, item -> StarterRow(item, Ds.body, { onPick(index) }) }
    }
}

/**
 * A chat's top bar: its name, then where it is in mono after a slash, and at the end Share and "···" (the chat menu). With [renaming] the
 * name becomes the rename field in place (Enter saves, Escape cancels) when the page can rename ([onRename]). The menu opens in place
 * from [onPick]; a page that shows it itself gives [onMenu]. A button with no data behind it isn't drawn.
 */
@Composable
fun ChatTopBar(
    title: String,
    modifier: Modifier = Modifier,
    meta: String? = null,
    pinned: Boolean = false,
    renaming: Boolean = false,
    onRename: ((String) -> Unit)? = null,
    onCancelRename: () -> Unit = {},
    onPick: ((ChatAction) -> Unit)? = null,
    onShare: (() -> Unit)? = null,
    onMenu: (() -> Unit)? = null,
) {
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(TopBarGap), verticalAlignment = Alignment.CenterVertically) {
        if (renaming && onRename != null) {
            RenameField(title, onRename, onCancelRename, Modifier.weight(1f))
        } else {
            Row(Modifier.weight(1f), horizontalArrangement = Arrangement.spacedBy(TopBarTitleGap), verticalAlignment = Alignment.CenterVertically) {
                DsText(title, Ds.title, Ds.text, singleLine = true)
                if (meta != null) {
                    DsText("/", Ds.label, Ds.text3)
                    DsText(meta, Ds.label, Ds.text3, Modifier.weight(1f, fill = false), singleLine = true)
                }
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(TopBarActionsGap), verticalAlignment = Alignment.CenterVertically) {
            if (onShare != null) DsIconButton(Lucide.Share, SHARE_LABEL, onShare, variant = DsIconButtonVariant.Ghost)
            when {
                onPick != null -> ChatMenu(onPick, pinned = pinned) { open, _ -> DsIconButton(Lucide.Ellipsis, OPTIONS_LABEL, open, variant = DsIconButtonVariant.Ghost) }
                onMenu != null -> DsIconButton(Lucide.Ellipsis, OPTIONS_LABEL, onMenu, variant = DsIconButtonVariant.Ghost)
            }
        }
    }
}

/**
 * The phone's top bar in a chat: back and the chat's menu on 44 targets, the title and who answers in it, centred, 52 tall over a stroke.
 * Who answers wears their 20 mascot. Without [onMenu] the right side stays empty.
 */
@Composable
fun PhoneChatNavBar(title: String, onBack: () -> Unit, modifier: Modifier = Modifier, who: ComposerAgent? = null, onMenu: (() -> Unit)? = null) {
    Column(modifier.testTag(PHONE_NAV_TAG).fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().height(NavHeight).padding(horizontal = NavSide),
            horizontalArrangement = Arrangement.spacedBy(NavGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NavTarget(Lucide.ChevronLeft, BACK_LABEL, NavBackGlyph, onBack)
            Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(NavTitleGap)) {
                DsText(title, Ds.phone, Ds.text, Modifier.semantics { heading() }, singleLine = true, weight = FontWeight.SemiBold)
                if (who != null) {
                    Row(Modifier.testTag(PHONE_WHO_TAG), horizontalArrangement = Arrangement.spacedBy(NavWhoGap), verticalAlignment = Alignment.CenterVertically) {
                        Mascot(who.crew, NavMascot)
                        DsText(who.name, Ds.caption, Ds.text3)
                    }
                }
            }
            if (onMenu != null) NavTarget(Lucide.Ellipsis, OPTIONS_LABEL, NavMenuGlyph, onMenu) else Spacer(Modifier.size(NavTarget))
        }
        DsRule()
    }
}

@Composable
private fun NavTarget(glyph: ai.nomi.designsystem.icon.NomiGlyph, label: String, size: Dp, onClick: () -> Unit) {
    Box(
        Modifier.size(NavTarget).clip(DsShapes.full).clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { DsIcon(glyph, size, Ds.text) }
}

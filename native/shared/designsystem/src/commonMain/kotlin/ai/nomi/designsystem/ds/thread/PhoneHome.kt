package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.generated.NomiPenRadius
import ai.nomi.designsystem.icon.Lucide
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// Home on a phone (frontend-new `ds/thread/PhoneHomeHero.svelte` and `PhoneAskCard.svelte`), in dp (1 Tailwind unit = 4).

const val PHONE_HOME_GRID_TAG = "home-grid"
const val PHONE_ASK_CARD_TAG = "phone-ask-card"
const val PHONE_HOME_MARK_TAG = "home-mark"
private const val HERO_MARK_DP = 96

private val HeroSide = 32.dp
private val HeroTop = 64.dp
private val HeroBottom = 40.dp
private val HeroMarkSize = HERO_MARK_DP.dp
private val HeroTitleGap = 24.dp
private val HeroIntroGap = 8.dp
private val HeroIntroMax = 320.dp
private val GridCell = 34.dp
private const val GRID_FADE_START = 0.4f
private const val GRID_FADE_END = 1f
private val GridLine = Hairline

private val CardInset = 14.dp
private val CardGap = 12.dp
private val CardRoomy = 64.dp
private val CardFieldMax = 160.dp
private val CardFieldLine = 24.sp
private val CardRowGap = 8.dp
private val CardButton = 36.dp
private val CardButtonGlyph = 18.dp
private val CardPillHeight = 32.dp
private val CardPillPad = 10.dp
private val CardPillGap = 6.dp
private val CardPillMascot = 20.dp
private val ModelTop = 4.dp
private const val FILL = 1f

private const val TO_LABEL = "Send to %s, change" // phone_home_to

/** Who a message goes to. */
data class PhoneAskTarget(val agent: Crew, val name: String)

/**
 * Home on a phone, the top of it: Nomi at 96 over the greeting in the phone's large title and the line on what to do, centred,
 * 24 under the mascot and 8 between, on a grid that fades out under them like the landing hero's.
 */
@Composable
fun PhoneHomeHero(title: String, intro: String, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth()) {
        val line = Ds.border
        Box(
            Modifier
                .testTag(PHONE_HOME_GRID_TAG)
                .matchParentSize()
                .graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }
                .drawWithContent {
                    // 1 line every 34, laid out from the centre and the top: `background-position: center top`.
                    val cell = GridCell.toPx()
                    val stroke = GridLine.toPx()
                    var x = (size.width - cell) / 2f
                    while (x > 0f) x -= cell
                    while (x < size.width) {
                        drawRect(line, Offset(x, 0f), androidx.compose.ui.geometry.Size(stroke, size.height))
                        x += cell
                    }
                    var y = 0f
                    while (y < size.height) {
                        drawRect(line, Offset(0f, y), androidx.compose.ui.geometry.Size(size.width, stroke))
                        y += cell
                    }
                    drawRect(
                        Brush.verticalGradient(GRID_FADE_START to Color.Black, GRID_FADE_END to Color.Transparent),
                        blendMode = BlendMode.DstIn,
                    )
                },
        )
        Column(
            Modifier.fillMaxWidth().padding(start = HeroSide, end = HeroSide, top = HeroTop, bottom = HeroBottom),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Mascot(Crew.Nomi, HeroMarkSize, Modifier.testTag(PHONE_HOME_MARK_TAG))
            DsText(
                title, Ds.phoneLarge.copy(textAlign = TextAlign.Center), Ds.text,
                Modifier.padding(top = HeroTitleGap).semantics { heading() },
            )
            DsText(
                intro, Ds.phone.copy(textAlign = TextAlign.Center), Ds.text2,
                Modifier.padding(top = HeroIntroGap).widthIn(max = HeroIntroMax),
            )
        }
    }
}

/** A 36 round or square button with a finger's 44 around it. */
@Composable
private fun AskButton(label: String, shape: androidx.compose.ui.graphics.Shape, fill: Color, enabled: Boolean = true, outline: Boolean = false, onClick: () -> Unit, content: @Composable () -> Unit) {
    Box(
        Modifier
            .size(targetHeight(CardButton))
            .focusProperties { canFocus = enabled }
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label; if (!enabled) disabled() },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier.size(CardButton).clip(shape).background(fill).then(if (outline) Modifier.border(Hairline, Ds.borderStrong, shape) else Modifier),
            contentAlignment = Alignment.Center,
        ) { content() }
    }
}

/**
 * Home's way to start a chat on a phone: a card (surface, strong outline, radius 18, inset 14, 12 apart) with the field at 16, then who it
 * goes to (a 32 pill with their mascot), the model in mono, and Send (36, round), the accent once there is something to send. With
 * [roomy] there is room for three lines before the row. A control with no data behind it ([to] with [onTo], [model] with [onModel],
 * [onAttach]) isn't drawn. With [attached] files a message may go without text; [blocked] holds Send. [onSend] gets the trimmed text,
 * and a second tap right after sending sends nothing.
 */
@Composable
fun PhoneAskCard(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    onSend: (String) -> Unit,
    modifier: Modifier = Modifier,
    to: PhoneAskTarget? = null,
    onTo: (() -> Unit)? = null,
    model: String? = null,
    onModel: (() -> Unit)? = null,
    busy: Boolean = false,
    roomy: Boolean = false,
    onAttach: (() -> Unit)? = null,
    attached: Boolean = false,
    blocked: Boolean = false,
    files: (@Composable () -> Unit)? = null,
    focus: FocusRequester? = null,
    clock: () -> Long = ::monotonicMillis,
) {
    val state = rememberComposerField(value, onValueChange, emptyList())
    val guard = rememberSendGuard(clock)
    val ready = (value.isNotBlank() || attached) && !blocked && !busy
    fun send() {
        if (!ready || !guard.settled()) return
        guard.sent()
        onSend(value.trim())
    }
    val shape = RoundedCornerShape(NomiPenRadius.xl3.dp)
    Column(
        modifier.testTag(PHONE_ASK_CARD_TAG).fillMaxWidth().clip(shape).background(Ds.surface).border(Hairline, Ds.borderStrong, shape).padding(CardInset),
        verticalArrangement = Arrangement.spacedBy(CardGap),
    ) {
        ComposerTextField(
            state, placeholder, Ds.phone.copy(lineHeight = CardFieldLine),
            Modifier.fillMaxWidth().heightIn(min = if (roomy) CardRoomy else 0.dp, max = CardFieldMax).then(if (focus != null) Modifier.focusRequester(focus) else Modifier),
            onKey = { event ->
                if (event.type == KeyEventType.KeyDown && event.key.isEnter() && !event.isShiftPressed) { send(); true } else false
            },
        )
        files?.invoke()
        Row(horizontalArrangement = Arrangement.spacedBy(CardRowGap), verticalAlignment = Alignment.CenterVertically) {
            if (onAttach != null) AskButton(ATTACH_LABEL, DsShapes.md, Color.Transparent, outline = true, onClick = onAttach) { DsIcon(Lucide.Plus, CardButtonGlyph, Ds.text2) }
            if (to != null && onTo != null) {
                Box(
                    Modifier
                        .height(targetHeight(CardPillHeight))
                        .focusProperties { canFocus = true }
                        .clickable(role = Role.Button, onClick = onTo)
                        .semantics { contentDescription = TO_LABEL.format(to.name) },
                    contentAlignment = Alignment.Center,
                ) {
                    Row(
                        Modifier.height(CardPillHeight).clip(DsShapes.full).background(Ds.surface2).padding(horizontal = CardPillPad),
                        horizontalArrangement = Arrangement.spacedBy(CardPillGap),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Mascot(to.agent, CardPillMascot)
                        DsText(to.name, Ds.phoneSm, Ds.text, singleLine = true)
                    }
                }
            }
            if (model != null && onModel != null) {
                Box(
                    Modifier.weight(FILL).heightIn(min = targetHeight(0.dp)).clickable(role = Role.Button, onClick = onModel).padding(vertical = ModelTop),
                    contentAlignment = Alignment.CenterStart,
                ) { DsText(model, Ds.label, Ds.text3, singleLine = true) }
            } else {
                Box(Modifier.weight(FILL))
            }
            AskButton(
                SEND_LABEL, DsShapes.full, if (ready) Ds.accent else Ds.surface2, enabled = ready, onClick = ::send,
            ) { DsIcon(Lucide.ArrowUp, CardButtonGlyph, if (ready) Ds.accentInk else Ds.text3) }
        }
    }
}

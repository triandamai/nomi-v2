package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.i18n.describedAs
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.dsShadow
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_phoneaskbar_ask_bar
import ai.nomi.designsystem.resources.ds_phoneaskbar_send
import org.jetbrains.compose.resources.stringResource

// Mobile / Ask Bar (frontend-new `ds/projects/PhoneAskBar.svelte`), in dp (1 Tailwind unit = 4).

private const val FILL = 1f
private val FormTop = 9.dp
private val FormBottom = 4.dp
private val FormSide = 16.dp
private val BarHeight = 52.dp
private val BarGap = 10.dp
private val TypingStart = 14.dp
private val TypingEnd = 6.dp
private val ButtonSide = 14.dp
private val SendSize = 40.dp
private val SendGlyph = 18.dp
private val BarMascot = 20.dp

private val ASK_BAR: String

    @Composable get() = stringResource(Res.string.ds_phoneaskbar_ask_bar)
private val SEND: String
    @Composable get() = stringResource(Res.string.ds_phoneaskbar_send)

/**
 * Mobile / Ask Bar, two ways. With [onAsk] (over the workspace preview) it's a 52 pill that goes to the chat when tapped. With [onSend] (at the
 * foot of a project's detail screen) it's the box 66 high under a top stroke: Koda's mascot, the field and, once something is typed, a 40 send
 * button; Enter sends the trimmed text and empties the field. [value] with [onValueChange] makes the field the caller's; without them it keeps its own.
 */
@Composable
fun PhoneAskBar(
    modifier: Modifier = Modifier,
    placeholder: String? = null,
    label: String? = null,
    value: String = "",
    onValueChange: ((String) -> Unit)? = null,
    onSend: ((String) -> Unit)? = null,
    onAsk: (() -> Unit)? = null,
) {
    // The web reads the typing field as `placeholder ?? label` and the button as `label ?? placeholder`.
    val words = placeholder ?: label
    if (onSend != null) {
        val requester = remember { FocusRequester() }
        var own by rememberSaveable { mutableStateOf(value) }
        val text = if (onValueChange != null) value else own
        fun change(next: String) = if (onValueChange != null) onValueChange(next) else own = next
        fun send() {
            val trimmed = text.trim()
            if (trimmed.isEmpty()) return
            change("")
            onSend(trimmed)
        }
        Column(modifier.fillMaxWidth().background(Ds.bg)) {
            DsRule()
            Box(Modifier.padding(start = FormSide, end = FormSide, top = FormTop, bottom = FormBottom)) {
                Row(
                    Modifier.fillMaxWidth().height(BarHeight).bar().clickable(interactionSource = null, indication = null) { requester.requestFocus() }.padding(start = TypingStart, end = TypingEnd),
                    horizontalArrangement = Arrangement.spacedBy(BarGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Mascot(Crew.Koda, BarMascot)
                    Box(Modifier.weight(FILL), contentAlignment = Alignment.CenterStart) {
                        if (text.isEmpty()) DsText(words.orEmpty(), Ds.body, Ds.text3, singleLine = true)
                        BasicTextField(
                            text,
                            ::change,
                            Modifier.fillMaxWidth().focusRequester(requester).semantics { contentDescription = words.orEmpty() }.onPreviewKeyEvent {
                                val enter = it.key == Key.Enter && it.type == KeyEventType.KeyDown
                                if (enter) send()
                                enter
                            },
                            textStyle = Ds.phone.copy(color = Ds.text),
                            cursorBrush = SolidColor(Ds.accent),
                            singleLine = true,
                            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                            keyboardActions = KeyboardActions(onSend = { send() }),
                        )
                    }
                    if (text.isNotBlank()) {
                        DsHitArea {
                            Box(
                                Modifier.size(SendSize).clip(CircleShape).background(Ds.surface2).clickable(role = Role.Button, onClick = ::send).describedAs(Res.string.ds_phoneaskbar_send),
                                contentAlignment = Alignment.Center,
                            ) { DsIcon(Lucide.ArrowUp, SendGlyph, Ds.text) }
                        }
                    }
                }
            }
        }
    } else {
        Row(
            modifier.fillMaxWidth().height(BarHeight).bar().clickable(role = Role.Button, enabled = onAsk != null, onClick = { onAsk?.invoke() }).padding(horizontal = ButtonSide),
            horizontalArrangement = Arrangement.spacedBy(BarGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mascot(Crew.Koda, BarMascot)
            DsText(label ?: placeholder ?: ASK_BAR, Ds.body, Ds.text3, Modifier.weight(FILL), singleLine = true)
        }
    }
}

/** A round surface with the float shadow and a border-strong outline drawn inside. */
@Composable
private fun Modifier.bar(): Modifier = this.dsShadow(DsShapes.full).clip(DsShapes.full).background(Ds.surface).border(Hairline, Ds.borderStrong, DsShapes.full)

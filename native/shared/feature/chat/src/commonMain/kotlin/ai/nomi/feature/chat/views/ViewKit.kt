package ai.nomi.feature.chat.views

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.nvCardSurface
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private val RingWidth = 2.dp
private val CoarseTarget = 44.dp
private val RingOffset = 2.dp

/** Shared v4 surface helper for generative view frames (`14dp`, `Nv.surface`, `1dp Nv.border`, `nvSpecular`). */
@Composable
internal fun Modifier.nvViewFrameSurface(shape: Shape = NvShapes.lg): Modifier =
    nvCardSurface(shape = shape, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)

/** A view's text: [style] in [color] (the style's own when unspecified, falling back to `Nv.text`). */
@Composable
internal fun ViewText(
    text: String,
    modifier: Modifier = Modifier,
    style: TextStyle = Ds.ui,
    color: Color = Color.Unspecified,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    textAlign: TextAlign? = null,
) {
    val ink = if (color != Color.Unspecified) color else style.color.takeOrElse { Nv.text }
    BasicText(
        text,
        modifier,
        style = style.copy(color = ink, textAlign = textAlign ?: style.textAlign),
        maxLines = maxLines,
        overflow = overflow,
    )
}

private inline fun Color.takeOrElse(block: () -> Color): Color = if (this != Color.Unspecified) this else block()

/** [fine] on a mouse; at least the 44 touch floor on a finger (`pointer-coarse:min-h-11`). */
@Composable
internal fun touchHeight(fine: Dp): Dp = if (NomiTheme.coarsePointer) maxOf(fine, CoarseTarget) else fine

/** The keyboard ring around a control of [shape], drawn in `Nv.accent` while it has focus. */
internal fun Modifier.viewFocusRing(shape: Shape): Modifier = composed {
    var focused by remember { mutableStateOf(false) }
    this.dsFocusRing(focused, shape, Nv.accent, RingWidth, RingOffset).onFocusChanged { focused = it.isFocused }
}

/** Who a view is from: the crew member its name ("Dana") or agent type ("money") names; Nomi otherwise. */
internal fun crewFor(agent: String?): Crew =
    Crew.entries.firstOrNull { it.displayName.equals(agent?.trim(), ignoreCase = true) } ?: Crew.forAgentType(agent)

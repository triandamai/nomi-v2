package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.CopyGlyph
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.chat.DislikeFeedback
import ai.nomi.designsystem.ds.chat.FeedbackSent
import ai.nomi.designsystem.ds.chat.RegenerateChoice
import ai.nomi.designsystem.ds.chat.RegenerateMenu
import ai.nomi.designsystem.ds.chat.ReplyFeedback
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.rememberCopier
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvShapes
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

const val RATING_UP = "up"
const val RATING_DOWN = "down"

/** What went wrong with a reply (`DislikeFeedback.svelte`), in the web's two rows. */
enum class DislikeReason(val wire: String, val label: String) {
    Inaccurate("inaccurate", "Not accurate"),
    Ignored("ignored", "Didn't do what I asked"),
    WrongCrew("wrong_crew", "Wrong crew member"),
    TooLong("too_long", "Too long"),
    Outdated("outdated", "Out of date"),
    Unsafe("unsafe", "Unsafe or harmful"),
    Other("other", "Other"),
}

/** How a reply is asked for again (`RegenerateMenu.svelte`). */
enum class RegenerateStyle(val wire: String, val label: String) {
    Again("again", "Try again"),
    Shorter("shorter", "Shorter"),
    Longer("longer", "Longer"),
    List("list", "As a list"),
}

/** A thumbs-down's details, as the form sends them. */
data class Dislike(val reasons: List<DislikeReason>, val note: String, val includeChat: Boolean)

/**
 * Where the feedback on one reply stands, beyond its stored rating: the "what went wrong" form open after a
 * thumbs-down, then the thanks ([sentWithChat]: whether the whole chat went with it).
 */
data class ReplyFeedbackState(val dislikeOpen: Boolean = false, val sentWithChat: Boolean? = null, val sending: Boolean = false)

/** What a reply's actions do; the defaults do nothing (screenshots, read-only threads). */
class ReplyHandlers(
    val rate: (messageId: String, rating: String?) -> Unit = { _, _ -> },
    val sendDislike: (messageId: String, Dislike) -> Unit = { _, _ -> },
    val closeDislike: (messageId: String) -> Unit = {},
    val delete: (messageId: String) -> Unit = {},
    val regenerate: (messageId: String, RegenerateStyle) -> Unit = { _, _ -> },
    /** Shares a link to the reply; calls back true once the link went to the share sheet or clipboard. */
    val share: (messageId: String, done: (Boolean) -> Unit) -> Unit = { _, _ -> },
)

private val ActionButtonShape = RoundedCornerShape(7.dp)
private val DesktopButtonSize = 28.dp
private val PhoneButtonSize = 36.dp
private val CoarseTouchSize = 44.dp
private val DesktopGlyphSize = 13.dp
private val PhoneGlyphSize = 17.dp
private val DividerHeight = 14.dp
private val BarStackGap = 12.dp

private enum class ActionPanel { None, Dislike, Sent }

@Composable
internal fun V4ReplyActionBar(
    text: String,
    onFeedback: suspend (ReplyFeedback?) -> Boolean,
    onDislike: suspend (Dislike) -> Boolean,
    modifier: Modifier = Modifier,
    feedback: ReplyFeedback? = null,
    onRegenerate: ((RegenerateChoice.Style) -> Unit)? = null,
    onShare: (() -> Unit)? = null,
    onDelete: (() -> Unit)? = null,
) {
    val scope = rememberCoroutineScope()
    var rated by remember(feedback) { mutableStateOf(feedback) }
    var panel by remember { mutableStateOf(ActionPanel.None) }
    var sentWithChat by remember { mutableStateOf(false) }
    var sending by remember { mutableStateOf(false) }
    val copier = rememberCopier()

    fun rate(next: ReplyFeedback) {
        val before = rated
        val value = if (rated == next) null else next
        rated = value
        scope.launch {
            if (!onFeedback(value)) rated = before
            else panel = if (value == ReplyFeedback.Disliked) ActionPanel.Dislike else ActionPanel.None
        }
    }

    @Composable
    fun actionRow(openRegenerate: (() -> Unit)?) {
        Row(
            modifier = Modifier.fillMaxWidth().semantics { contentDescription = "Reply actions" },
            horizontalArrangement = Arrangement.spacedBy(2.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            V4ActionIcon(
                glyph = Lucide.Copy,
                label = if (copier.copied) "Copied" else "Copy",
                onClick = { copier.copy(text) },
                active = copier.copied,
                phone = false,
            ) { tint ->
                CopyGlyph(copier.copied, DesktopGlyphSize, tint)
            }
            V4ActionIcon(
                glyph = Lucide.ThumbsUp,
                label = "Good reply",
                onClick = { rate(ReplyFeedback.Liked) },
                active = rated == ReplyFeedback.Liked,
                phone = false,
            )
            V4ActionIcon(
                glyph = Lucide.ThumbsDown,
                label = "Bad reply",
                onClick = { rate(ReplyFeedback.Disliked) },
                active = rated == ReplyFeedback.Disliked,
                phone = false,
            )
            if (onShare != null) {
                V4ActionIcon(
                    glyph = Lucide.Share,
                    label = "Share",
                    onClick = onShare,
                    phone = false,
                )
            }
            if (openRegenerate != null) {
                V4ActionIcon(
                    glyph = Lucide.Refresh,
                    label = "Regenerate",
                    onClick = openRegenerate,
                    phone = false,
                )
            }
            if (onDelete != null) {
                Box(
                    Modifier
                        .padding(horizontal = 4.dp)
                        .width(1.dp)
                        .height(DividerHeight)
                        .background(Nv.border),
                )
                V4ActionIcon(
                    glyph = Lucide.Trash,
                    label = "Delete reply",
                    onClick = onDelete,
                    phone = false,
                )
            }
        }
    }

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(BarStackGap)) {
        if (onRegenerate != null) {
            RegenerateMenu(
                onPick = { choice -> if (choice is RegenerateChoice.WithStyle) onRegenerate(choice.style) },
            ) { open, _ -> actionRow(open) }
        } else {
            actionRow(null)
        }
        when (panel) {
            ActionPanel.Dislike -> DislikeFeedback(
                onSend = { reasons, note, includeChat ->
                    scope.launch {
                        sending = true
                        if (onDislike(Dislike(reasons.map { DislikeReason.entries[it.ordinal] }, note, includeChat))) {
                            sentWithChat = includeChat
                            panel = ActionPanel.Sent
                        }
                        sending = false
                    }
                },
                onCancel = { panel = ActionPanel.None },
                sending = sending,
            )
            ActionPanel.Sent -> FeedbackSent(withChat = sentWithChat)
            ActionPanel.None -> Unit
        }
    }
}

@Composable
internal fun V4PhoneReplyActionBar(
    text: String,
    modifier: Modifier = Modifier,
    feedback: ReplyFeedback? = null,
    onLike: (() -> Unit)? = null,
    onDislike: (() -> Unit)? = null,
    onShare: (() -> Unit)? = null,
    onMore: (() -> Unit)? = null,
) {
    val copier = rememberCopier()
    Row(
        modifier = modifier.semantics { contentDescription = "Reply actions" },
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        V4ActionIcon(
            glyph = Lucide.Copy,
            label = if (copier.copied) "Copied" else "Copy",
            onClick = { copier.copy(text) },
            active = copier.copied,
            phone = true,
        ) { tint ->
            CopyGlyph(copier.copied, PhoneGlyphSize, tint)
        }
        if (onLike != null) {
            V4ActionIcon(
                glyph = Lucide.ThumbsUp,
                label = "Good reply",
                onClick = onLike,
                active = feedback == ReplyFeedback.Liked,
                phone = true,
            )
        }
        if (onDislike != null) {
            V4ActionIcon(
                glyph = Lucide.ThumbsDown,
                label = "Bad reply",
                onClick = onDislike,
                active = feedback == ReplyFeedback.Disliked,
                phone = true,
            )
        }
        if (onShare != null) {
            V4ActionIcon(
                glyph = Lucide.Share,
                label = "Share",
                onClick = onShare,
                phone = true,
            )
        }
        if (onMore != null) {
            V4ActionIcon(
                glyph = Lucide.Ellipsis,
                label = "More",
                onClick = onMore,
                phone = true,
            )
        }
    }
}

@Composable
private fun V4ActionIcon(
    glyph: NomiGlyph,
    label: String,
    onClick: () -> Unit,
    phone: Boolean,
    active: Boolean = false,
    content: (@Composable (Color) -> Unit)? = null,
) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    var focused by remember { mutableStateOf(false) }

    val targetBg = when {
        active -> Nv.accentSoft
        hovered || pressed -> Nv.surfaceHover
        else -> Color.Transparent
    }
    val targetInk = when {
        active -> Nv.accentText
        hovered || pressed -> Nv.text
        else -> Nv.text3
    }
    val bg by animateColorAsState(
        targetValue = targetBg,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs),
        label = "nv-action-bg",
    )
    val ink by animateColorAsState(
        targetValue = targetInk,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs),
        label = "nv-action-ink",
    )
    val scale by animateFloatAsState(
        targetValue = if (pressed) 0.92f else 1f,
        animationSpec = if (NomiTheme.reducedMotion) snap() else NvMotion.tween(NvMotion.fastMs),
        label = "nv-action-scale",
    )
    val buttonSize = when {
        NomiTheme.coarsePointer || isPhoneLayout() -> maxOf(if (phone) PhoneButtonSize else DesktopButtonSize, CoarseTouchSize)
        phone -> PhoneButtonSize
        else -> DesktopButtonSize
    }
    val glyphSize = if (phone) PhoneGlyphSize else DesktopGlyphSize

    Box(
        Modifier
            .size(buttonSize)
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
            .dsFocusRing(focused, NvShapes.xs, Nv.accent, 2.dp, offset = 1.dp)
            .clip(ActionButtonShape)
            .background(bg, ActionButtonShape)
            .onFocusChanged { focused = it.isFocused }
            .clickable(
                interactionSource = interaction,
                indication = null,
                role = Role.Button,
                onClick = onClick,
            )
            .semantics {
                contentDescription = label
                selected = active
            },
        contentAlignment = Alignment.Center,
    ) {
        if (content != null) content(ink) else DsIcon(glyph, glyphSize, ink)
    }
}

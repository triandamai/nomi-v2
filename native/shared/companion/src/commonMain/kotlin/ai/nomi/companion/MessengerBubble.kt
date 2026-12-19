package ai.nomi.companion

import ai.nomi.designsystem.icon.NomiIcon
import ai.nomi.designsystem.icon.NomiIcons
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.FaceMood
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.shape.agentIdentity
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

const val MESSENGER_BUBBLE_TAG = "messenger-bubble"
const val BUBBLE_SPEECH_CARD_TAG = "bubble-speech-card"
const val BUBBLE_QUICK_CHAT_TAG = "bubble-quick-chat"

val BubbleSizeDp = 60.dp
val DismissTargetSizeDp = 56.dp

/** The companion panel's widest and tallest; hosts shrink it to the room beside the head. */
val QuickChatWidth = 320.dp
val QuickChatMaxHeight = 340.dp

/** The space between the head and what opens beside it. */
val BubblePanelGap = 10.dp

private val SpeechCardMaxWidth = 264.dp
private val BubbleShadow = 10.dp
private val CardShadow = 14.dp
private val CardPadding = 14.dp
private val SpeechPadding = 12.dp
private val BadgeHeight = 18.dp
private val BadgePadX = 5.dp
private const val BADGE_MAX = 99
private val RowGap = BubblePanelGap
private val SmallGap = 6.dp
private val BorderWidth = 1.dp
private const val TITLE_WEIGHT = 700
private const val PREVIEW_MAX_LINES = 2
private const val CAPTURED_SCALE = 1.18f
private const val NORMAL_SCALE = 1f
private const val EXPANDED_HEAD_SCALE = 0.92f
private const val EXPAND_DURATION_MS = 210
private const val COLLAPSE_DURATION_MS = 170
private const val LIQUID_FADE_IN_MS = 160
private const val LIQUID_FADE_OUT_MS = 130
private const val LIQUID_INITIAL_SCALE = 0.86f
private const val SLIDE_OFFSET_DIVISOR = 10
private const val ORIGIN_START = 0f
private const val ORIGIN_END = 1f
private const val ORIGIN_TOP = 0f
private const val ORIGIN_CENTER = 0.5f
private const val ORIGIN_BOTTOM = 1f
private const val LOOK_ACROSS = 0.6f
private const val LOOK_ALONG = 0.8f
private const val LOOK_FULL = 1f
private const val LOOK_LEVEL = 0f

/**
 * Messenger-style floating chat-head bubble (`AgentShape` 60dp with Nomi's live eyes, unread badge, speech peek card,
 * and expandable live-activity card).
 *
 * Hosts that render the bubble head and expanded/peek card in separate containers (to keep the head pixel-locked and
 * avoid resizing an OS overlay window during animation) should use [MessengerBubbleHead] and [MessengerBubbleOverlayCard]
 * directly.
 */
@Composable
fun MessengerBubble(
    state: CompanionUiState,
    onTapHead: () -> Unit,
    onOpenLink: (String) -> Unit,
    onOpenApp: () -> Unit,
    modifier: Modifier = Modifier,
    dockedRight: Boolean = true,
    lookAt: Offset? = null,
    liquidStretchX: Float = NORMAL_SCALE,
    liquidStretchY: Float = NORMAL_SCALE,
    onDragStart: () -> Unit = {},
    onDragBy: (Offset) -> Unit = {},
    onDragEnd: () -> Unit = {},
    onDismiss: (() -> Unit)? = null,
    overview: CompanionOverview = CompanionOverview(),
    onAsk: (text: String, sessionId: String?) -> Unit = { _, _ -> },
    onNewConversation: () -> Unit = {},
    onOpenConversation: () -> Unit = onOpenApp,
    opensUp: Boolean = false,
    panelMaxHeight: Dp = QuickChatMaxHeight,
    panelMaxWidth: Dp = QuickChatWidth,
    dragging: Boolean = false,
) {
    if (state is CompanionUiState.Snoozed) return

    Column(
        modifier = modifier.testTag(MESSENGER_BUBBLE_TAG),
        horizontalAlignment = if (dockedRight) Alignment.End else Alignment.Start,
        verticalArrangement = Arrangement.spacedBy(BubblePanelGap),
    ) {
        if (opensUp) {
            MessengerBubbleOverlayCard(
                state = state,
                overview = overview,
                dockedRight = dockedRight,
                opensUp = true,
                panelMaxWidth = panelMaxWidth,
                panelMaxHeight = panelMaxHeight,
                onTapCard = onTapHead,
                onOpenLink = onOpenLink,
                onOpenApp = onOpenApp,
                onClose = onTapHead,
                onDismiss = onDismiss,
                onAsk = onAsk,
                onNewConversation = onNewConversation,
                onOpenConversation = onOpenConversation,
            )
        }
        MessengerBubbleHead(
            state = state,
            dockedRight = dockedRight,
            opensUp = opensUp,
            dragging = dragging,
            lookAt = lookAt,
            liquidStretchX = liquidStretchX,
            liquidStretchY = liquidStretchY,
            onTapHead = onTapHead,
            onDragStart = onDragStart,
            onDragBy = onDragBy,
            onDragEnd = onDragEnd,
        )
        if (!opensUp) {
            MessengerBubbleOverlayCard(
                state = state,
                overview = overview,
                dockedRight = dockedRight,
                opensUp = false,
                panelMaxWidth = panelMaxWidth,
                panelMaxHeight = panelMaxHeight,
                onTapCard = onTapHead,
                onOpenLink = onOpenLink,
                onOpenApp = onOpenApp,
                onClose = onTapHead,
                onDismiss = onDismiss,
                onAsk = onAsk,
                onNewConversation = onNewConversation,
                onOpenConversation = onOpenConversation,
            )
        }
    }
}

/** Fixed-size 60dp bubble head with live eyes, unread pill, and drag/tap handling. */
@Composable
fun MessengerBubbleHead(
    state: CompanionUiState,
    dockedRight: Boolean,
    opensUp: Boolean,
    dragging: Boolean,
    lookAt: Offset?,
    liquidStretchX: Float = NORMAL_SCALE,
    liquidStretchY: Float = NORMAL_SCALE,
    onTapHead: () -> Unit,
    onDragStart: () -> Unit = {},
    onDragBy: (Offset) -> Unit = {},
    onDragEnd: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    if (state is CompanionUiState.Snoozed) return
    val workingSignal = when (state) {
        is CompanionUiState.Working -> state
        is CompanionUiState.Expanded -> state.working?.let { CompanionUiState.Working(it.agentType, it.phase) }
        else -> null
    }
    val card = when (state) {
        is CompanionUiState.Peeking -> state.card
        is CompanionUiState.Expanded -> state.card
        else -> null
    }
    val unreadCount = when (state) {
        is CompanionUiState.Idle -> state.unreadCount
        is CompanionUiState.Working -> state.unreadCount
        is CompanionUiState.Peeking -> state.unreadCount
        is CompanionUiState.Expanded -> state.unreadCount
        CompanionUiState.Snoozed -> 0
    }
    val agentKey = workingSignal?.agentType ?: card?.agentType
    val identity = agentKey?.let(::agentIdentity) ?: NomiIdentity
    val isExpanded = state is CompanionUiState.Expanded
    val towardScreen = if (dockedRight) -LOOK_FULL else LOOK_FULL
    val faceLook = lookAt ?: when (state) {
        is CompanionUiState.Expanded -> Offset(towardScreen * LOOK_ACROSS, if (opensUp) -LOOK_ALONG else LOOK_ALONG)
        is CompanionUiState.Peeking -> Offset(towardScreen, LOOK_LEVEL)
        else -> null
    }
    val faceMood = when {
        dragging || state is CompanionUiState.Peeking -> FaceMood.Happy
        workingSignal != null -> FaceMood.Thinking
        else -> FaceMood.Idle
    }
    BubbleHead(
        identity = identity,
        mood = faceMood,
        expanded = isExpanded,
        unreadCount = unreadCount,
        lookAt = faceLook,
        liquidStretchX = liquidStretchX,
        liquidStretchY = liquidStretchY,
        onClick = onTapHead,
        onDragStart = onDragStart,
        onDragBy = onDragBy,
        onDragEnd = onDragEnd,
        modifier = modifier,
    )
}

/**
 * The expanded activity card or peek speech card, animated purely via GPU transforms (`fade` + `scale` + subtle
 * `slide`) so hosting it in its own container/window never resizes the bubble head or triggers per-frame OS window
 * reallocations.
 */
@Composable
fun MessengerBubbleOverlayCard(
    state: CompanionUiState,
    overview: CompanionOverview,
    dockedRight: Boolean,
    opensUp: Boolean,
    panelMaxWidth: Dp,
    panelMaxHeight: Dp,
    onTapCard: () -> Unit,
    onOpenLink: (String) -> Unit,
    onOpenApp: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    onDismiss: (() -> Unit)? = null,
    onAsk: (text: String, sessionId: String?) -> Unit = { _, _ -> },
    onNewConversation: () -> Unit = {},
    onOpenConversation: () -> Unit = onOpenApp,
) {
    val isExpanded = state is CompanionUiState.Expanded
    val isPeeking = state is CompanionUiState.Peeking
    val card = when (state) {
        is CompanionUiState.Peeking -> state.card
        is CompanionUiState.Expanded -> state.card
        else -> null
    }
    val expandFloatSpec = tween<Float>(durationMillis = EXPAND_DURATION_MS, easing = FastOutSlowInEasing)
    val collapseFloatSpec = tween<Float>(durationMillis = COLLAPSE_DURATION_MS, easing = FastOutSlowInEasing)
    val expandOffsetSpec = tween<IntOffset>(durationMillis = EXPAND_DURATION_MS, easing = FastOutSlowInEasing)
    val collapseOffsetSpec = tween<IntOffset>(durationMillis = COLLAPSE_DURATION_MS, easing = FastOutSlowInEasing)
    val cardOrigin = TransformOrigin(
        pivotFractionX = if (dockedRight) ORIGIN_END else ORIGIN_START,
        pivotFractionY = if (opensUp) ORIGIN_BOTTOM else ORIGIN_TOP,
    )
    val slideOffset: (Int) -> Int = { fullHeight ->
        val delta = fullHeight / SLIDE_OFFSET_DIVISOR
        if (opensUp) delta else -delta
    }

    Box(modifier, contentAlignment = if (dockedRight) Alignment.TopEnd else Alignment.TopStart) {
        AnimatedVisibility(
            visible = isExpanded,
            enter = fadeIn(tween(LIQUID_FADE_IN_MS)) +
                scaleIn(expandFloatSpec, initialScale = LIQUID_INITIAL_SCALE, transformOrigin = cardOrigin) +
                slideInVertically(expandOffsetSpec, initialOffsetY = slideOffset),
            exit = fadeOut(tween(LIQUID_FADE_OUT_MS)) +
                scaleOut(collapseFloatSpec, targetScale = LIQUID_INITIAL_SCALE, transformOrigin = cardOrigin) +
                slideOutVertically(collapseOffsetSpec, targetOffsetY = slideOffset),
        ) {
            BubbleQuickChatCard(
                card = card,
                working = (state as? CompanionUiState.Expanded)?.working,
                overview = overview,
                onOpenLink = onOpenLink,
                onOpenApp = onOpenApp,
                onClose = onClose,
                onDismiss = onDismiss,
                onAsk = onAsk,
                onNewConversation = onNewConversation,
                onOpenConversation = onOpenConversation,
                maxWidth = panelMaxWidth,
                maxHeight = panelMaxHeight,
            )
        }
        AnimatedVisibility(
            visible = isPeeking && card != null,
            enter = fadeIn(tween(LIQUID_FADE_IN_MS)) +
                scaleIn(expandFloatSpec, initialScale = LIQUID_INITIAL_SCALE, transformOrigin = cardOrigin) +
                slideInVertically(expandOffsetSpec, initialOffsetY = slideOffset),
            exit = fadeOut(tween(LIQUID_FADE_OUT_MS)) +
                scaleOut(collapseFloatSpec, targetScale = LIQUID_INITIAL_SCALE, transformOrigin = cardOrigin) +
                slideOutVertically(collapseOffsetSpec, targetOffsetY = slideOffset),
        ) {
            card?.let {
                BubbleSpeechCard(
                    card = it,
                    onClick = onTapCard,
                )
            }
        }
    }
}

@Composable
private fun BubbleHead(
    identity: ai.nomi.designsystem.shape.AgentIdentity,
    mood: FaceMood,
    expanded: Boolean,
    unreadCount: Int,
    lookAt: Offset?,
    liquidStretchX: Float,
    liquidStretchY: Float,
    onClick: () -> Unit,
    onDragStart: () -> Unit,
    onDragBy: (Offset) -> Unit,
    onDragEnd: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val interaction = remember { MutableInteractionSource() }
    var coordinates by remember { mutableStateOf<LayoutCoordinates?>(null) }
    var lastWindowPos by remember { mutableStateOf<Offset?>(null) }
    val currentOnDragStart by rememberUpdatedState(onDragStart)
    val currentOnDragBy by rememberUpdatedState(onDragBy)
    val currentOnDragEnd by rememberUpdatedState(onDragEnd)
    val baseScale by animateFloatAsState(
        targetValue = if (expanded) EXPANDED_HEAD_SCALE else NORMAL_SCALE,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioLowBouncy,
            stiffness = Spring.StiffnessMediumLow,
        ),
        label = "bubble-head-liquid-scale",
    )
    Box(
        modifier
            .size(BubbleSizeDp)
            .onGloballyPositioned { coordinates = it }
            .graphicsLayer {
                scaleX = baseScale * liquidStretchX
                scaleY = baseScale * liquidStretchY
            }
            .pointerInput(Unit) {
                detectDragGestures(
                    onDragStart = { startOffset ->
                        lastWindowPos = coordinates?.localToWindow(startOffset)
                        currentOnDragStart()
                    },
                    onDragEnd = {
                        lastWindowPos = null
                        currentOnDragEnd()
                    },
                    onDragCancel = {
                        lastWindowPos = null
                        currentOnDragEnd()
                    },
                    onDrag = { change, dragAmount ->
                        change.consume()
                        val coords = coordinates
                        if (coords != null && coords.isAttached) {
                            val currentWindow = coords.localToWindow(change.position)
                            val delta = lastWindowPos?.let { currentWindow - it } ?: dragAmount
                            lastWindowPos = currentWindow
                            currentOnDragBy(delta)
                        } else {
                            currentOnDragBy(dragAmount)
                        }
                    },
                )
            }
            .clickable(interaction, indication = null, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        AgentShape(
            identity = identity,
            size = BubbleSizeDp,
            face = true,
            lookAt = lookAt,
            live = true,
            mood = mood,
        )
        if (unreadCount > 0) {
            Box(Modifier.align(Alignment.TopEnd)) {
                BubbleUnreadBadge(unreadCount)
            }
        }
    }
}

@Composable
private fun BubbleUnreadBadge(count: Int) {
    val label = if (count > BADGE_MAX) "$BADGE_MAX+" else count.toString()
    Box(
        Modifier
            .height(BadgeHeight)
            .widthIn(min = BadgeHeight)
            .clip(NvShapes.pill)
            .background(Nv.accent, NvShapes.pill)
            .padding(horizontal = BadgePadX),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            style = TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.SemiBold,
                fontSize = 10.sp,
                lineHeight = 12.sp,
                color = Nv.accentInk,
            ).tabular(),
            maxLines = 1,
            softWrap = false,
        )
    }
}

/** Speech-bubble card that pops out beside the head during [CompanionUiState.Peeking]. */
@Composable
fun BubbleSpeechCard(
    card: CompanionCard,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shape = NvShapes.lg
    Column(
        modifier
            .testTag(BUBBLE_SPEECH_CARD_TAG)
            .widthIn(max = SpeechCardMaxWidth)
            .shadow(CardShadow, shape)
            .clip(shape)
            .background(Nv.elevated, shape)
            .border(BorderWidth, Nv.borderStrong, shape)
            .clickable(onClick = onClick)
            .padding(SpeechPadding),
        verticalArrangement = Arrangement.spacedBy(SmallGap),
    ) {
        Text(
            text = card.title,
            style = NvType.control.copy(fontWeight = FontWeight(TITLE_WEIGHT)),
            color = Nv.text,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Text(
            text = card.body,
            style = NvType.meta,
            color = Nv.text2,
            maxLines = PREVIEW_MAX_LINES,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/** The companion panel, opened from the bubble: crew at work, recent chats, projects, and answers in place. */
@Composable
fun BubbleQuickChatCard(
    card: CompanionCard?,
    working: ai.nomi.data.CompanionSignal.Working?,
    overview: CompanionOverview,
    onOpenLink: (String) -> Unit,
    onOpenApp: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    onDismiss: (() -> Unit)? = null,
    onAsk: (text: String, sessionId: String?) -> Unit = { _, _ -> },
    onNewConversation: () -> Unit = {},
    onOpenConversation: () -> Unit = onOpenApp,
    maxWidth: Dp = QuickChatWidth,
    maxHeight: Dp = QuickChatMaxHeight,
) {
    val shape = NvShapes.lg
    CompanionPanel(
        overview = overview,
        card = card,
        working = working,
        palette = surfacePalette(),
        onAsk = onAsk,
        onOpenLink = onOpenLink,
        onOpenApp = onOpenApp,
        onNewConversation = onNewConversation,
        onOpenConversation = onOpenConversation,
        modifier = modifier
            .testTag(BUBBLE_QUICK_CHAT_TAG)
            .widthIn(max = maxWidth)
            .heightIn(max = maxHeight)
            .shadow(CardShadow, shape)
            .clip(shape)
            .background(Nv.elevated, shape)
            .border(BorderWidth, Nv.borderStrong, shape)
            .padding(CardPadding),
        trailing = {
            IconButton(onClick = onDismiss ?: onClose) {
                NomiIcon(
                    NomiIcons.Close,
                    contentDescription = if (onDismiss != null) "Hide bubble" else "Collapse",
                    tint = Nv.text3,
                )
            }
        },
    )
}

/** Bottom-center dismiss target shown while dragging the Messenger bubble on Android. */
@Composable
fun BubbleDismissTarget(
    captured: Boolean,
    modifier: Modifier = Modifier,
) {
    val scale by animateFloatAsState(
        if (captured) CAPTURED_SCALE else NORMAL_SCALE,
        MaterialTheme.motionScheme.defaultSpatialSpec(),
        label = "dismiss-scale",
    )
    Box(
        modifier
            .size(DismissTargetSizeDp)
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
            .shadow(BubbleShadow, CircleShape)
            .clip(CircleShape)
            .background(Nv.elevated, CircleShape)
            .then(if (captured) Modifier.background(Nv.dangerSoft, CircleShape) else Modifier)
            .border(BorderWidth, if (captured) Nv.danger else Nv.borderStrong, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        NomiIcon(
            NomiIcons.Close,
            contentDescription = "Dismiss bubble",
            tint = if (captured) Nv.danger else Nv.text,
        )
    }
}

/** Plays the companion's sound for each change of [state] (opening, closing, a new peek) while it's on screen. */
@Composable
fun PlayCompanionSounds(state: CompanionUiState, sounds: CompanionSounds) {
    var previous by remember { mutableStateOf<CompanionUiState?>(null) }
    LaunchedEffect(state) {
        sounds.changed(previous, state)
        previous = state
    }
}

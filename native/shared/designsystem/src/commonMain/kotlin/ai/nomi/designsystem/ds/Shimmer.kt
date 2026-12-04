package ai.nomi.designsystem.ds

import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private const val SHIMMER_MS = 1400
private const val SHIMMER_FROM = -1f
private const val SHIMMER_TO = 2f
private const val SHIMMER_SPAN = 1.6f

private val ShimmerHairline = 1.dp
private val RowPadX = 16.dp
private val RowPadY = 12.dp
private val RowGap = 12.dp
private val LineGap = 8.dp
private val AvatarSize = 36.dp
private val SmallAvatar = 24.dp
private val TitleHeight = 13.dp
private val BodyHeight = 10.dp
private val TimeWidth = 36.dp
private val BubblePadX = 16.dp
private val BubblePadY = 12.dp
private val BubbleHeight = 40.dp
private val ThreadGap = 18.dp
private val ThreadMaxWidth = 720.dp
private val DetailPad = 16.dp
private val DetailGap = 16.dp
private val TileSize = 44.dp
private val PillHeight = 36.dp
private val CardPad = 14.dp
private val NavBarHeight = 52.dp
private val SwitchHeight = 36.dp
private val ChatRowTitleWidths = listOf(156.dp, 184.dp, 132.dp, 172.dp, 148.dp, 164.dp)
private val ChatRowPreviewWidths = listOf(220.dp, 196.dp, 240.dp, 180.dp, 210.dp, 190.dp)

/**
 * `dsShimmer`: `Ds.surface2` with a smooth horizontal sweep of `Ds.surface` across it.
 * Holds completely still under [NomiTheme.reducedMotion].
 */
@Composable
fun Modifier.dsShimmer(shape: Shape = DsShapes.xs): Modifier {
    val base = Ds.surface2
    val sweep = Ds.surface
    val clear = sweep.copy(alpha = 0f)
    val position = if (NomiTheme.reducedMotion) {
        null
    } else {
        rememberInfiniteTransition(label = "ds-shimmer").animateFloat(
            initialValue = SHIMMER_FROM,
            targetValue = SHIMMER_TO,
            animationSpec = infiniteRepeatable(tween(SHIMMER_MS, easing = LinearEasing), RepeatMode.Restart),
            label = "ds-shimmer-pos",
        ).value
    }
    return this.clip(shape).background(base).drawBehind {
        if (position != null) {
            val offset = -size.width * position
            drawRect(
                Brush.horizontalGradient(
                    colors = listOf(clear, sweep, clear),
                    startX = offset,
                    endX = offset + size.width * SHIMMER_SPAN,
                ),
            )
        }
    }
}

/** A single shimmering skeleton bar, either fixed-width or filling the available width when [width] is null. */
@Composable
fun ShimmerBar(
    width: Dp?,
    height: Dp,
    modifier: Modifier = Modifier,
    shape: Shape = DsShapes.xs,
) {
    val sized = if (width != null) modifier.widthIn(max = width).width(width) else modifier.fillMaxWidth()
    Box(sized.height(height).dsShimmer(shape))
}

/** Shimmer placeholder for the Chats list while sessions load. */
@Composable
fun ChatListShimmer(
    rows: Int = 6,
    label: String = "Loading chats",
    modifier: Modifier = Modifier,
) {
    Column(
        modifier
            .fillMaxWidth()
            .semantics {
                contentDescription = label
                liveRegion = LiveRegionMode.Polite
            },
    ) {
        repeat(rows) { index ->
            val titleW = ChatRowTitleWidths[index % ChatRowTitleWidths.size]
            val previewW = ChatRowPreviewWidths[index % ChatRowPreviewWidths.size]
            Row(
                Modifier.fillMaxWidth().padding(horizontal = RowPadX, vertical = RowPadY),
                horizontalArrangement = Arrangement.spacedBy(RowGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.size(AvatarSize).dsShimmer(DsShapes.full))
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(LineGap)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        ShimmerBar(titleW, TitleHeight)
                        ShimmerBar(TimeWidth, BodyHeight)
                    }
                    ShimmerBar(previewW, BodyHeight)
                }
            }
            if (index < rows - 1) DsRule()
        }
    }
}

/** Shimmer placeholder for a conversation thread while messages load. */
@Composable
fun ChatThreadShimmer(
    label: String = "Loading chat",
    modifier: Modifier = Modifier,
) {
    Column(
        modifier
            .widthIn(max = ThreadMaxWidth)
            .fillMaxWidth()
            .padding(horizontal = RowPadX, vertical = DetailPad)
            .semantics {
                contentDescription = label
                liveRegion = LiveRegionMode.Polite
            },
        verticalArrangement = Arrangement.spacedBy(ThreadGap),
    ) {
        // User turn (right-aligned bubble)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            Box(Modifier.width(196.dp).height(BubbleHeight).dsShimmer(DsShapes.xl))
        }
        // Assistant turn (avatar + name + 3 lines)
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(LineGap)) {
            Row(horizontalArrangement = Arrangement.spacedBy(LineGap), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(SmallAvatar).dsShimmer(DsShapes.full))
                ShimmerBar(64.dp, TitleHeight)
            }
            ShimmerBar(null, BodyHeight)
            ShimmerBar(260.dp, BodyHeight)
            ShimmerBar(180.dp, BodyHeight)
        }
        // Second user turn
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            Box(Modifier.width(152.dp).height(BubbleHeight).dsShimmer(DsShapes.xl))
        }
        // Second assistant turn
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(LineGap)) {
            Row(horizontalArrangement = Arrangement.spacedBy(LineGap), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(SmallAvatar).dsShimmer(DsShapes.full))
                ShimmerBar(72.dp, TitleHeight)
            }
            ShimmerBar(null, BodyHeight)
            ShimmerBar(220.dp, BodyHeight)
        }
    }
}

/** Shimmer placeholder for the phone Project Detail screen while project data loads. */
@Composable
fun ProjectDetailShimmer(
    label: String = "Loading a project",
    modifier: Modifier = Modifier,
) {
    Column(
        modifier
            .fillMaxWidth()
            .padding(DetailPad)
            .semantics {
                contentDescription = label
                liveRegion = LiveRegionMode.Polite
            },
        verticalArrangement = Arrangement.spacedBy(DetailGap),
    ) {
        // Header tile + title + live status line
        Row(horizontalArrangement = Arrangement.spacedBy(RowGap), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(TileSize).dsShimmer(DsShapes.md))
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(LineGap)) {
                ShimmerBar(164.dp, 16.dp)
                ShimmerBar(120.dp, BodyHeight)
            }
        }
        // Action pills row
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(LineGap)) {
            Box(Modifier.weight(1f).height(PillHeight).dsShimmer(DsShapes.full))
            Box(Modifier.weight(1f).height(PillHeight).dsShimmer(DsShapes.full))
        }
        // "What's in this project" 4-row summary card
        Column(
            Modifier
                .fillMaxWidth()
                .clip(DsShapes.xl)
                .background(Ds.surface)
                .border(ShimmerHairline, Ds.border, DsShapes.xl)
                .padding(CardPad),
            verticalArrangement = Arrangement.spacedBy(RowGap),
        ) {
            repeat(4) { idx ->
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    ShimmerBar(72.dp, TitleHeight)
                    ShimmerBar(if (idx % 2 == 0) 110.dp else 88.dp, BodyHeight)
                }
                if (idx < 3) DsRule()
            }
        }
        // Recent chat card
        Column(
            Modifier
                .fillMaxWidth()
                .clip(DsShapes.xl)
                .background(Ds.surface)
                .border(ShimmerHairline, Ds.border, DsShapes.xl)
                .padding(CardPad),
            verticalArrangement = Arrangement.spacedBy(LineGap),
        ) {
            ShimmerBar(148.dp, TitleHeight)
            ShimmerBar(96.dp, BodyHeight)
        }
    }
}

/** Shimmer placeholder for a Project Workspace while the project lookup resolves. */
@Composable
fun ProjectWorkspaceShimmer(
    label: String = "Opening project",
    modifier: Modifier = Modifier,
) {
    Column(
        modifier
            .fillMaxSize()
            .background(Ds.bg)
            .statusBarsPadding()
            .semantics {
                contentDescription = label
                liveRegion = LiveRegionMode.Polite
            },
    ) {
        // ProjectNav shimmer row
        Row(
            Modifier.fillMaxWidth().height(NavBarHeight).padding(horizontal = RowPadX),
            horizontalArrangement = Arrangement.spacedBy(RowGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.size(28.dp).dsShimmer(DsShapes.full))
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                ShimmerBar(132.dp, TitleHeight)
                ShimmerBar(84.dp, BodyHeight)
            }
            Box(Modifier.width(76.dp).height(30.dp).dsShimmer(DsShapes.full))
            Box(Modifier.size(28.dp).dsShimmer(DsShapes.full))
        }
        // WorkspaceSwitch (Chat | Preview) shimmer bar
        Box(Modifier.fillMaxWidth().padding(horizontal = RowPadX, vertical = 6.dp).height(SwitchHeight).dsShimmer(DsShapes.md))
        Spacer(Modifier.height(4.dp))
        // Thread shimmer inside the workspace
        ChatThreadShimmer(label = "")
    }
}

package ai.nomi.companion

import kotlin.math.hypot

private const val HALF = 2

/** Bounds and insets of the screen in pixels, used for Messenger-style edge snapping and dismiss hit-testing. */
data class ScreenAreaPx(
    val widthPx: Int,
    val heightPx: Int,
    val marginPx: Int,
    val topInsetPx: Int = 0,
    val bottomInsetPx: Int = 0,
)

/** Pixel coordinates of the top-left corner of the floating bubble. */
data class BubblePointPx(val x: Int, val y: Int)

/**
 * Clamps [point] so a bubble of [bubbleSizePx] stays inside [area]'s safe vertical and horizontal bounds.
 */
fun clampBubblePosition(point: BubblePointPx, bubbleSizePx: Int, area: ScreenAreaPx): BubblePointPx {
    val minX = area.marginPx
    val maxX = (area.widthPx - bubbleSizePx - area.marginPx).coerceAtLeast(minX)
    val minY = area.topInsetPx + area.marginPx
    val maxY = (area.heightPx - area.bottomInsetPx - bubbleSizePx - area.marginPx).coerceAtLeast(minY)
    return BubblePointPx(
        x = point.x.coerceIn(minX, maxX),
        y = point.y.coerceIn(minY, maxY),
    )
}

/**
 * Snaps a released bubble at [point] (with optional horizontal velocity [velocityXPxPerSec]) to the left or right
 * screen edge, clamping its vertical coordinate to the safe area.
 */
fun snapToEdge(
    point: BubblePointPx,
    bubbleSizePx: Int,
    area: ScreenAreaPx,
    velocityXPxPerSec: Float = 0f,
    flingThresholdPxPerSec: Float = 800f,
): BubblePointPx {
    val clamped = clampBubblePosition(point, bubbleSizePx, area)
    val leftX = area.marginPx
    val rightX = (area.widthPx - bubbleSizePx - area.marginPx).coerceAtLeast(leftX)
    val centerX = point.x + bubbleSizePx / HALF
    val snapRight = when {
        velocityXPxPerSec >= flingThresholdPxPerSec -> true
        velocityXPxPerSec <= -flingThresholdPxPerSec -> false
        else -> centerX >= area.widthPx / HALF
    }
    return BubblePointPx(
        x = if (snapRight) rightX else leftX,
        y = clamped.y,
    )
}

/**
 * Center of the bottom-center dismiss target in screen pixels.
 */
fun dismissTargetCenter(area: ScreenAreaPx, bottomOffsetPx: Int): BubblePointPx = BubblePointPx(
    x = area.widthPx / HALF,
    y = area.heightPx - area.bottomInsetPx - bottomOffsetPx,
)

/**
 * True when the center of a bubble at [bubbleTopLeft] (size [bubbleSizePx]) is within [captureRadiusPx] of the
 * bottom-center dismiss target.
 */
fun isInsideDismissTarget(
    bubbleTopLeft: BubblePointPx,
    bubbleSizePx: Int,
    area: ScreenAreaPx,
    bottomOffsetPx: Int,
    captureRadiusPx: Int,
): Boolean {
    val target = dismissTargetCenter(area, bottomOffsetPx)
    val bubbleCenterX = bubbleTopLeft.x + bubbleSizePx / HALF
    val bubbleCenterY = bubbleTopLeft.y + bubbleSizePx / HALF
    val distance = hypot((bubbleCenterX - target.x).toDouble(), (bubbleCenterY - target.y).toDouble())
    return distance <= captureRadiusPx
}

/** Which side of the head the companion panel opens on, and how tall it may be there. */
data class PanelPlacement(val opensUp: Boolean, val maxHeightPx: Int)

/**
 * Where the panel opens for a head at [bubbleAnchor]: below it when [panelHeightPx] fits there, above it when it
 * fits there instead, and otherwise on the roomier side, shrunk to that room. [gapPx] is the space between the head
 * and the panel. The head itself never moves.
 */
fun panelPlacement(
    bubbleAnchor: BubblePointPx,
    bubbleSizePx: Int,
    panelHeightPx: Int,
    gapPx: Int,
    area: ScreenAreaPx,
): PanelPlacement {
    val roomBelow = area.heightPx - area.bottomInsetPx - area.marginPx - (bubbleAnchor.y + bubbleSizePx) - gapPx
    val roomAbove = bubbleAnchor.y - (area.topInsetPx + area.marginPx) - gapPx
    return when {
        roomBelow >= panelHeightPx -> PanelPlacement(opensUp = false, maxHeightPx = panelHeightPx)
        roomAbove >= panelHeightPx -> PanelPlacement(opensUp = true, maxHeightPx = panelHeightPx)
        roomAbove > roomBelow -> PanelPlacement(opensUp = true, maxHeightPx = roomAbove.coerceAtLeast(0))
        else -> PanelPlacement(opensUp = false, maxHeightPx = roomBelow.coerceAtLeast(0))
    }
}

/**
 * Computes the top-left window `(x, y)` for an overlay view of measured size `([viewWidthPx], [viewHeightPx])`
 * holding the head at [bubbleAnchor] (size [bubbleSizePx]) and whatever opens beside it. The head stays where it is:
 * the window grows away from the edge it's docked to ([dockedRight]) and downward, or upward when [opensUp] (the
 * head is then at the window's bottom). The result is clamped to [area] only as a last resort.
 */
fun resolveOverlayWindowPosition(
    bubbleAnchor: BubblePointPx,
    bubbleSizePx: Int,
    viewWidthPx: Int,
    viewHeightPx: Int,
    dockedRight: Boolean,
    area: ScreenAreaPx,
    opensUp: Boolean = false,
): BubblePointPx {
    val effectiveW = viewWidthPx.coerceAtLeast(bubbleSizePx)
    val effectiveH = viewHeightPx.coerceAtLeast(bubbleSizePx)
    val minX = area.marginPx
    val maxX = (area.widthPx - effectiveW - area.marginPx).coerceAtLeast(minX)
    val rawX = if (dockedRight) bubbleAnchor.x + bubbleSizePx - effectiveW else bubbleAnchor.x
    val rawY = if (opensUp) bubbleAnchor.y + bubbleSizePx - effectiveH else bubbleAnchor.y
    val minY = area.topInsetPx + area.marginPx
    val maxY = (area.heightPx - area.bottomInsetPx - effectiveH - area.marginPx).coerceAtLeast(minY)
    return BubblePointPx(
        x = rawX.coerceIn(minX, maxX),
        y = rawY.coerceIn(minY, maxY),
    )
}

package ai.nomi.companion

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class BubblePhysicsTest {
    private val area = ScreenAreaPx(
        widthPx = 1080,
        heightPx = 2400,
        marginPx = 24,
        topInsetPx = 80,
        bottomInsetPx = 100,
    )
    private val bubbleSize = 180

    @Test
    fun snapsToNearestHorizontalEdgeAndClampsVerticalInsets() {
        val leftRelease = snapToEdge(BubblePointPx(x = 200, y = 10), bubbleSize, area)
        assertEquals(24, leftRelease.x)
        assertEquals(104, leftRelease.y) // topInsetPx (80) + marginPx (24)

        val rightRelease = snapToEdge(BubblePointPx(x = 600, y = 2500), bubbleSize, area)
        assertEquals(1080 - 180 - 24, rightRelease.x)
        assertEquals(2400 - 100 - 180 - 24, rightRelease.y)
    }

    @Test
    fun flingVelocityOverridesMidpointSide() {
        val flungRightFromLeft = snapToEdge(
            point = BubblePointPx(x = 120, y = 500),
            bubbleSizePx = bubbleSize,
            area = area,
            velocityXPxPerSec = 1200f,
        )
        assertEquals(1080 - 180 - 24, flungRightFromLeft.x)
    }

    @Test
    fun detectsDropInsideBottomCenterDismissTarget() {
        val target = dismissTargetCenter(area, bottomOffsetPx = 160)
        val insideTopLeft = BubblePointPx(x = target.x - bubbleSize / 2, y = target.y - bubbleSize / 2)
        assertTrue(
            isInsideDismissTarget(
                bubbleTopLeft = insideTopLeft,
                bubbleSizePx = bubbleSize,
                area = area,
                bottomOffsetPx = 160,
                captureRadiusPx = 140,
            ),
        )

        val farTopLeft = BubblePointPx(x = 24, y = 400)
        assertFalse(
            isInsideDismissTarget(
                bubbleTopLeft = farTopLeft,
                bubbleSizePx = bubbleSize,
                area = area,
                bottomOffsetPx = 160,
                captureRadiusPx = 140,
            ),
        )
    }

    @Test
    fun opensThePanelBelowTheHeadWhenThereIsRoom() {
        val anchor = BubblePointPx(x = 1080 - bubbleSize - 24, y = 400)
        val placement = panelPlacement(anchor, bubbleSize, panelHeightPx = 900, gapPx = 30, area = area)
        assertFalse(placement.opensUp)
        assertEquals(900, placement.maxHeightPx)
    }

    @Test
    fun opensThePanelAboveTheHeadWhenBelowIsTooShort() {
        // Bottom right: 2400 - 100 - 24 - (2000 + 180) - 30 = 66 below, plenty above.
        val anchor = BubblePointPx(x = 1080 - bubbleSize - 24, y = 2000)
        val placement = panelPlacement(anchor, bubbleSize, panelHeightPx = 900, gapPx = 30, area = area)
        assertTrue(placement.opensUp)
        assertEquals(900, placement.maxHeightPx)
    }

    @Test
    fun whenNeitherSideFitsThePanelTakesTheRoomierSideAndShrinksToIt() {
        val short = area.copy(heightPx = 1200)
        // Above: 700 - 104 - 30 = 566. Below: 1200 - 100 - 24 - 880 - 30 = 166.
        val anchor = BubblePointPx(x = 24, y = 700)
        val placement = panelPlacement(anchor, bubbleSize, panelHeightPx = 900, gapPx = 30, area = short)
        assertTrue(placement.opensUp)
        assertEquals(566, placement.maxHeightPx)
    }

    @Test
    fun theHeadStaysOnItsEdgeWhenThePanelOpensAbove() {
        val anchor = BubblePointPx(x = 1080 - bubbleSize - 24, y = 2000)
        val resolved = resolveOverlayWindowPosition(
            bubbleAnchor = anchor,
            bubbleSizePx = bubbleSize,
            viewWidthPx = 840,
            viewHeightPx = 900,
            dockedRight = true,
            area = area,
            opensUp = true,
        )
        // The window's right and bottom edges are the head's, so the head doesn't move.
        assertEquals(anchor.x + bubbleSize, resolved.x + 840)
        assertEquals(anchor.y + bubbleSize, resolved.y + 900)
    }

    @Test
    fun theHeadStaysOnItsEdgeWhenThePanelOpensBelow() {
        val anchor = BubblePointPx(x = 24, y = 400)
        val resolved = resolveOverlayWindowPosition(
            bubbleAnchor = anchor,
            bubbleSizePx = bubbleSize,
            viewWidthPx = 840,
            viewHeightPx = 900,
            dockedRight = false,
            area = area,
        )
        assertEquals(anchor, resolved)
    }
}

package ai.nomi.companion

import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect

actual fun Modifier.bubbleSystemGestureExclusion(edgeMarginPx: Float): Modifier =
    systemGestureExclusion { coordinates ->
        Rect(
            left = -edgeMarginPx,
            top = -edgeMarginPx,
            right = coordinates.size.width + edgeMarginPx,
            bottom = coordinates.size.height + edgeMarginPx,
        )
    }

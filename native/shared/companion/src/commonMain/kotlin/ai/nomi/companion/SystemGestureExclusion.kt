package ai.nomi.companion

import androidx.compose.ui.Modifier

/**
 * Excludes the bubble head's bounds (expanded by [edgeMarginPx] to reach the screen edge) from
 * Android's system back gesture so horizontal drags across the screen are not intercepted.
 * No-op on platforms without edge gesture exclusion.
 */
expect fun Modifier.bubbleSystemGestureExclusion(edgeMarginPx: Float): Modifier

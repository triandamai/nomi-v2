package ai.nomi.app.nav

import androidx.compose.animation.AnimatedContentTransitionScope
import androidx.compose.animation.ContentTransform
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.ui.unit.Density
import androidx.navigation3.scene.Scene

// Smooth native transitions for every navigation:
// - Top-level tab switches cross-fade cleanly without sliding.
// - Push/pop detail navigations slide horizontally with subtle parallax + fade.
// - Reduced motion swaps pages at once.

private const val TAB_IN_MS = 220
private const val TAB_OUT_MS = 140
private const val PUSH_IN_MS = 320
private const val PUSH_FADE_MS = 240
private const val PUSH_OUT_MS = 220
private const val POP_IN_MS = 280
private const val POP_OUT_MS = 240
private const val PUSH_SLIDE_DIVISOR = 4
private const val PARALLAX_DIVISOR = 10

private val OutEasing = CubicBezierEasing(0.3f, 0f, 0.8f, 0.15f)
private val InEasing = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)

private fun <T : Any> Scene<T>.isTopLevelTab(): Boolean {
    val top = entries.lastOrNull()?.contentKey
    return top in TopLevelRoutes || top in PhoneTabs
}

private fun tabSwitch(): ContentTransform =
    fadeIn(tween(TAB_IN_MS, easing = InEasing)) togetherWith
        fadeOut(tween(TAB_OUT_MS, easing = OutEasing))

private fun pushTransform(): ContentTransform =
    (fadeIn(tween(PUSH_FADE_MS, easing = InEasing)) +
        slideInHorizontally(tween(PUSH_IN_MS, easing = InEasing)) { it / PUSH_SLIDE_DIVISOR }) togetherWith
        (fadeOut(tween(PUSH_OUT_MS, easing = OutEasing)) +
            slideOutHorizontally(tween(PUSH_OUT_MS, easing = OutEasing)) { -it / PARALLAX_DIVISOR })

private fun popTransform(): ContentTransform =
    (fadeIn(tween(POP_IN_MS, easing = InEasing)) +
        slideInHorizontally(tween(POP_IN_MS, easing = InEasing)) { -it / PARALLAX_DIVISOR }) togetherWith
        (fadeOut(tween(POP_OUT_MS, easing = OutEasing)) +
            slideOutHorizontally(tween(POP_OUT_MS, easing = OutEasing)) { it / PUSH_SLIDE_DIVISOR })

/** The three specs [androidx.navigation3.ui.NavDisplay] takes, for the current density and motion setting. */
class PageTransitions(
    @Suppress("unused") private val density: Density,
    private val reducedMotion: Boolean,
) {
    private fun <T : Any> AnimatedContentTransitionScope<Scene<T>>.resolve(back: Boolean): ContentTransform = when {
        reducedMotion -> EnterTransition.None togetherWith ExitTransition.None
        initialState.isTopLevelTab() && targetState.isTopLevelTab() -> tabSwitch()
        back -> popTransform()
        else -> pushTransform()
    }

    fun <T : Any> forward(): AnimatedContentTransitionScope<Scene<T>>.() -> ContentTransform = { resolve(back = false) }

    fun <T : Any> back(): AnimatedContentTransitionScope<Scene<T>>.() -> ContentTransform = { resolve(back = true) }

    fun <T : Any> predictiveBack(): AnimatedContentTransitionScope<Scene<T>>.(Int) -> ContentTransform = { resolve(back = true) }
}

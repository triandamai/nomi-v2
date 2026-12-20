package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.generated.NomiV4Aura
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

const val NV_COMPOSER_FRAME_TAG = "nv_composer_frame"

private const val FOCUS_SPIN_MS = 6000
private const val ACTIVE_SPIN_MS = 4500
private const val AURA_BREATHE_MS = 2800
private const val HALO_BREATHE_MS = 2200
private const val SHIMMER_TEXT_MS = 1800
private val ComposerBorderWidth = 1.5.dp

private data class AuraSpot(val cx: Float, val cy: Float, val rx: Float, val ry: Float, val color: Color)

private data class CachedAuraSpot(
    val brush: Brush,
    val center: Offset,
    val radius: Float,
    val scaleX: Float,
    val scaleY: Float,
)

private fun Modifier.drawAuraSpotsCached(spots: List<AuraSpot>): Modifier = drawWithCache {
    val cached = spots.map { spot ->
        val center = Offset(size.width * spot.cx, size.height * spot.cy)
        val radiusX = (size.width * spot.rx).coerceAtLeast(1f)
        val radiusY = (size.height * spot.ry).coerceAtLeast(1f)
        val radius = maxOf(radiusX, radiusY)
        CachedAuraSpot(
            brush = Brush.radialGradient(
                0f to spot.color,
                0.72f to Color.Transparent,
                1f to Color.Transparent,
                center = center,
                radius = radius,
            ),
            center = center,
            radius = radius,
            scaleX = radiusX / radius,
            scaleY = radiusY / radius,
        )
    }
    onDrawBehind {
        cached.forEach { spot ->
            withTransform({
                scale(scaleX = spot.scaleX, scaleY = spot.scaleY, pivot = spot.center)
            }) {
                drawCircle(
                    brush = spot.brush,
                    radius = spot.radius,
                    center = spot.center,
                )
            }
        }
    }
}

@Composable
fun NvAuraBackdrop(
    modifier: Modifier = Modifier,
    washOpacity: Float? = null,
    active: Boolean = false,
) {
    val opacity = washOpacity ?: Nv.auraWashOpacity
    val a1 = Nv.aura1
    val a2 = Nv.aura2
    val a3 = Nv.aura3
    val a4 = Nv.aura4
    val a5 = Nv.aura5
    val spots = remember(a1, a2, a3, a4, a5) {
        listOf(
            AuraSpot(0.18f, 0.12f, 0.60f, 0.55f, a1),
            AuraSpot(0.84f, 0.18f, 0.52f, 0.52f, a2),
            AuraSpot(0.32f, 0.86f, 0.48f, 0.50f, a3),
            AuraSpot(0.78f, 0.76f, 0.52f, 0.48f, a4),
            AuraSpot(0.52f, 0.96f, 0.42f, 0.42f, a5),
        )
    }
    val animate = active && !NomiTheme.reducedMotion
    val pulse = if (animate) {
        val transition = rememberInfiniteTransition(label = "nv-aura-backdrop")
        val value by transition.animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(
                animation = tween(durationMillis = AURA_BREATHE_MS, easing = FastOutSlowInEasing),
                repeatMode = RepeatMode.Reverse,
            ),
            label = "nv-aura-backdrop-pulse",
        )
        value
    } else {
        0f
    }
    val effectiveAlpha = when {
        animate -> (opacity * (1f + 0.35f * pulse)).coerceAtMost(1f)
        active -> (opacity * 1.18f).coerceAtMost(1f)
        else -> opacity
    }
    val effectiveScale = if (animate) 1f + 0.06f * pulse else 1f
    Box(
        modifier
            .graphicsLayer {
                alpha = effectiveAlpha
                scaleX = effectiveScale
                scaleY = effectiveScale
            }
            .drawAuraSpotsCached(spots),
    )
}

@Composable
fun NvAuraHalo(
    modifier: Modifier = Modifier,
    size: Dp = 220.dp,
    active: Boolean = false,
) {
    val a1 = Nv.aura1
    val a2 = Nv.aura2
    val a3 = Nv.aura3
    val a4 = Nv.aura4
    val a5 = Nv.aura5
    val opacity = if (Nv.dark) 0.48f else 0.58f
    val spots = remember(a1, a2, a3, a4, a5) {
        listOf(
            AuraSpot(0.34f, 0.34f, 0.48f, 0.48f, a1),
            AuraSpot(0.66f, 0.36f, 0.46f, 0.46f, a2),
            AuraSpot(0.36f, 0.66f, 0.46f, 0.46f, a3),
            AuraSpot(0.66f, 0.64f, 0.48f, 0.48f, a4),
            AuraSpot(0.50f, 0.72f, 0.42f, 0.42f, a5),
        )
    }
    val animate = active && !NomiTheme.reducedMotion
    val pulse = if (animate) {
        val transition = rememberInfiniteTransition(label = "nv-aura-halo")
        val value by transition.animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(
                animation = tween(durationMillis = HALO_BREATHE_MS, easing = FastOutSlowInEasing),
                repeatMode = RepeatMode.Reverse,
            ),
            label = "nv-aura-halo-pulse",
        )
        value
    } else {
        0f
    }
    val effectiveAlpha = when {
        animate -> (opacity * (0.95f + 0.45f * pulse)).coerceAtMost(1f)
        active -> (opacity * 1.2f).coerceAtMost(1f)
        else -> opacity
    }
    val effectiveScale = if (animate) 0.96f + 0.14f * pulse else 1f
    Box(
        modifier
            .size(size)
            .graphicsLayer {
                alpha = effectiveAlpha
                scaleX = effectiveScale
                scaleY = effectiveScale
            }
            .drawAuraSpotsCached(spots),
    )
}

@Composable
fun NvComposerFrame(
    focused: Boolean,
    active: Boolean,
    modifier: Modifier = Modifier,
    shape: Shape? = null,
    content: @Composable BoxScope.() -> Unit,
) {
    val mobile = isPhoneLayout()
    val outerShape = shape ?: if (mobile) NvShapes.composerMobile else NvShapes.xl
    val innerShape = shape ?: RoundedCornerShape((if (mobile) 20.5f else 16.5f).dp)
    val a1 = Nv.aura1
    val a2 = Nv.aura2
    val a3 = Nv.aura3
    val a4 = Nv.aura4
    val a5 = Nv.aura5
    val borderStrong = Nv.borderStrong
    val surface = Nv.surface
    val specular = Nv.specular
    val floatShadows = nvFloatShadows()

    val spinEnabled = (focused || active) && !NomiTheme.reducedMotion
    val angle = if (spinEnabled) {
        val transition = rememberInfiniteTransition(label = "nv-composer-rim")
        val animated by transition.animateFloat(
            initialValue = 0f,
            targetValue = 360f,
            animationSpec = infiniteRepeatable(
                animation = tween(
                    durationMillis = if (active) ACTIVE_SPIN_MS else FOCUS_SPIN_MS,
                    easing = LinearEasing,
                ),
                repeatMode = RepeatMode.Restart,
            ),
            label = "nv-composer-angle",
        )
        animated
    } else {
        0f
    }

    val activeColors = remember {
        val base = NomiV4Aura.activeStops.map(::Color)
        base + base.first()
    }
    val focusedColors = remember(a1, a2, a3, a4, a5) {
        listOf(a1, a2, a4, a5, a3, a1)
    }

    Box(
        modifier
            .testTag(NV_COMPOSER_FRAME_TAG)
            .nvLayeredShadow(outerShape, floatShadows)
            .clip(outerShape)
            .drawBehind {
                if (!focused && !active) {
                    drawRect(
                        brush = Brush.linearGradient(
                            0f to a1,
                            0.42f to borderStrong,
                            0.78f to a4,
                            1f to a3,
                            start = Offset.Zero,
                            end = Offset(size.width, size.height),
                        ),
                    )
                } else {
                    val colors = if (active) activeColors else focusedColors
                    val pivot = Offset(size.width / 2f, size.height / 2f)
                    val sweepRadius = maxOf(size.width, size.height) * 1.5f
                    withTransform({
                        rotate(degrees = angle, pivot = pivot)
                    }) {
                        drawCircle(
                            brush = Brush.sweepGradient(colors = colors, center = pivot),
                            radius = sweepRadius,
                            center = pivot,
                        )
                    }
                }
            }
            .padding(ComposerBorderWidth),
    ) {
        Box(
            Modifier
                .clip(innerShape)
                .background(surface, innerShape)
                .nvSpecularInset(innerShape, specular, yInset = 0.dp),
            content = content,
        )
    }
}

@Composable
fun NvShimmerText(
    text: String,
    style: TextStyle,
    modifier: Modifier = Modifier,
    active: Boolean = true,
) {
    val baseColor = if (style.color != Color.Unspecified) style.color.copy(alpha = 0.58f) else Nv.text3
    val highlightColor = if (style.color != Color.Unspecified) style.color else Nv.text

    if (!active || NomiTheme.reducedMotion) {
        val staticColor = if (style.color != Color.Unspecified) style.color else Nv.text2
        Text(text = text, style = style.copy(color = staticColor), modifier = modifier)
        return
    }

    var textWidth by remember { mutableFloatStateOf(240f) }
    val transition = rememberInfiniteTransition(label = "nv-shimmer-text")
    val progress by transition.animateFloat(
        initialValue = -0.6f,
        targetValue = 1.6f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = SHIMMER_TEXT_MS, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "nv-shimmer-text-pos",
    )
    val span = (textWidth * 0.55f).coerceAtLeast(48f)
    val startX = textWidth * progress - span / 2f
    val brush = Brush.linearGradient(
        colors = listOf(baseColor, highlightColor, baseColor),
        start = Offset(startX, 0f),
        end = Offset(startX + span, 0f),
    )
    Text(
        text = text,
        style = style.copy(brush = brush),
        modifier = modifier.onSizeChanged { size ->
            if (size.width > 0) textWidth = size.width.toFloat()
        },
    )
}

package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.generated.NomiV4Layout
import ai.nomi.designsystem.generated.NomiV4Motion
import ai.nomi.designsystem.generated.NomiV4Radius
import ai.nomi.designsystem.generated.NomiV4Shadows
import ai.nomi.designsystem.generated.NomiV4Type
import ai.nomi.designsystem.generated.V4ShadowLayer
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.TweenSpec
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

object Nv {
    val bg: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.bg)
    val rail: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.rail)
    val surface: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.surface)
    val surface2: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.surface2)
    val surfaceHover: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.surfaceHover)
    val elevated: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.elevated)
    val border: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.border)
    val borderStrong: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.borderStrong)
    val inputBorder: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.inputBorder)
    val imgOutline: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.imgOutline)
    val text: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.text)
    val text2: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.text2)
    val text3: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.text3)
    val accent: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.accent)
    val accentInk: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.accentInk)
    val accentSoft: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.accentSoft)
    val accentText: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.accentText)
    val warn: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.warn)
    val warnSoft: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.warnSoft)
    val warnBadgeBg: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.warnBadgeBg)
    val warnBadgeInk: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.warnBadgeInk)
    val danger: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.danger)
    val dangerSoft: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.dangerSoft)
    val info: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.info)
    val infoSoft: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.infoSoft)
    val violet: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.violet)
    val violetSoft: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.violetSoft)
    val aura1: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.aura1)
    val aura2: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.aura2)
    val aura3: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.aura3)
    val aura4: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.aura4)
    val aura5: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.aura5)
    val canvasDot: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.canvasDot)
    val specular: Color @Composable @ReadOnlyComposable get() = Color(NomiTheme.v4.specular)
    val auraWashOpacity: Float @Composable @ReadOnlyComposable get() = NomiTheme.v4.auraWashOpacity
    val dark: Boolean @Composable @ReadOnlyComposable get() = NomiTheme.dark
}

object NvShapes {
    val xs = RoundedCornerShape(NomiV4Radius.xs.dp)
    val sm = RoundedCornerShape(NomiV4Radius.sm.dp)
    val md = RoundedCornerShape(NomiV4Radius.md.dp)
    val lg = RoundedCornerShape(NomiV4Radius.lg.dp)
    val xl = RoundedCornerShape(NomiV4Radius.xl.dp)
    val composerMobile = RoundedCornerShape(NomiV4Radius.composerMobile.dp)
    val sheet = RoundedCornerShape(topStart = NomiV4Radius.sheet.dp, topEnd = NomiV4Radius.sheet.dp)
    val pill = RoundedCornerShape(NomiV4Radius.pill.dp)
}

object NvType {
    private val centeredLineHeight = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None)

    val kpi: TextStyle
        @Composable @ReadOnlyComposable get() = TextStyle(
            fontFamily = NomiTheme.families.sans,
            fontWeight = FontWeight.SemiBold,
            fontSize = NomiV4Type.kpi.sp,
            lineHeight = 28.sp,
            letterSpacing = (-0.6f).sp,
            lineHeightStyle = centeredLineHeight,
        ).tabular()

    val title: TextStyle
        @Composable get() {
            val mobile = isPhoneLayout()
            val size = if (mobile) NomiV4Type.titleMobile else NomiV4Type.titleDesktop
            return TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.SemiBold,
                fontSize = size.sp,
                lineHeight = (if (mobile) 21f else 20f).sp,
                letterSpacing = (size * -0.015f).sp,
                lineHeightStyle = centeredLineHeight,
            )
        }

    val body: TextStyle
        @Composable get() {
            val mobile = isPhoneLayout()
            val size = if (mobile) NomiV4Type.bodyMobile else NomiV4Type.bodyDesktop
            return TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.Normal,
                fontSize = size.sp,
                lineHeight = (if (mobile) 21.5f else 21f).sp,
                lineHeightStyle = centeredLineHeight,
            )
        }

    val control: TextStyle
        @Composable get() {
            val mobile = isPhoneLayout()
            val size = if (mobile) NomiV4Type.controlMobile else NomiV4Type.controlDesktop
            return TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.Medium,
                fontSize = size.sp,
                lineHeight = (if (mobile) 19f else 18f).sp,
                lineHeightStyle = centeredLineHeight,
            )
        }

    val meta: TextStyle
        @Composable get() {
            val mobile = isPhoneLayout()
            val size = if (mobile) NomiV4Type.metaMobile else NomiV4Type.metaDesktop
            return TextStyle(
                fontFamily = NomiTheme.families.sans,
                fontWeight = FontWeight.Normal,
                fontSize = size.sp,
                lineHeight = (if (mobile) 17f else 16f).sp,
                lineHeightStyle = centeredLineHeight,
            )
        }

    val mono: TextStyle
        @Composable get() {
            val mobile = isPhoneLayout()
            val size = if (mobile) NomiV4Type.controlMobile else NomiV4Type.controlDesktop
            return TextStyle(
                fontFamily = NomiTheme.families.mono,
                fontWeight = FontWeight.Normal,
                fontSize = size.sp,
                lineHeight = (if (mobile) 20f else 19f).sp,
                lineHeightStyle = centeredLineHeight,
            )
        }

    val monoSm: TextStyle
        @Composable get() {
            val mobile = isPhoneLayout()
            val size = if (mobile) NomiV4Type.metaMobile else NomiV4Type.metaDesktop
            return TextStyle(
                fontFamily = NomiTheme.families.mono,
                fontWeight = FontWeight.Normal,
                fontSize = size.sp,
                lineHeight = (if (mobile) 17f else 16f).sp,
                lineHeightStyle = centeredLineHeight,
            )
        }

    fun TextStyle.tabular(): TextStyle = copy(fontFeatureSettings = "tnum")
}

fun TextStyle.tabular(): TextStyle = copy(fontFeatureSettings = "tnum")

object NvMotion {
    const val fastMs: Int = NomiV4Motion.fastMs
    const val baseMs: Int = NomiV4Motion.baseMs
    const val menuMs: Int = NomiV4Motion.menuMs
    const val sheetMs: Int = NomiV4Motion.sheetMs

    val easeOut: Easing = CubicBezierEasing(
        NomiV4Motion.easeOut.x1,
        NomiV4Motion.easeOut.y1,
        NomiV4Motion.easeOut.x2,
        NomiV4Motion.easeOut.y2,
    )

    val easeInOut: Easing = CubicBezierEasing(
        NomiV4Motion.easeInOut.x1,
        NomiV4Motion.easeInOut.y1,
        NomiV4Motion.easeInOut.x2,
        NomiV4Motion.easeInOut.y2,
    )

    val easeDrawer: Easing = CubicBezierEasing(
        NomiV4Motion.easeDrawer.x1,
        NomiV4Motion.easeDrawer.y1,
        NomiV4Motion.easeDrawer.x2,
        NomiV4Motion.easeDrawer.y2,
    )

    fun <T> tween(durationMs: Int = fastMs, easing: Easing = easeOut): TweenSpec<T> =
        androidx.compose.animation.core.tween(durationMillis = durationMs, easing = easing)
}

internal fun Outline.asPath(): Path = when (this) {
    is Outline.Rectangle -> Path().apply { addRect(rect) }
    is Outline.Rounded -> Path().apply { addRoundRect(roundRect) }
    is Outline.Generic -> path
}

internal fun Modifier.nvSpecularInset(shape: Shape, color: Color, yInset: Dp = 0.dp): Modifier =
    drawWithContent {
        drawContent()
        val strokePx = 1.dp.toPx()
        val y = yInset.toPx() + strokePx / 2f
        val path = shape.createOutline(size, layoutDirection, this).asPath()
        clipPath(path) {
            drawLine(
                color = color,
                start = Offset(0f, y),
                end = Offset(size.width, y),
                strokeWidth = strokePx,
            )
        }
    }

@Composable
fun Modifier.nvSpecular(shape: Shape, color: Color? = null): Modifier {
    val resolved = color ?: Nv.specular
    return nvSpecularInset(shape, resolved, yInset = 0.dp)
}

@Composable
fun Modifier.nvCardSurface(
    shape: Shape = NvShapes.lg,
    fill: Color? = null,
    borderColor: Color? = null,
    showSpecular: Boolean = true,
): Modifier {
    val resolvedFill = fill ?: Nv.surface
    val resolvedBorder = borderColor ?: Nv.border
    val resolvedSpecular = Nv.specular
    val clipped = this.clip(shape).background(resolvedFill, shape)
    val highlighted = if (showSpecular) clipped.nvSpecularInset(shape, resolvedSpecular, yInset = 1.dp) else clipped
    return highlighted.border(1.dp, resolvedBorder, shape)
}

@Composable
fun Modifier.nvImgOutline(shape: Shape): Modifier {
    val outlineColor = Nv.imgOutline
    return this
        .clip(shape)
        .drawWithContent {
            drawContent()
            val strokePx = 1.dp.toPx()
            val outline = shape.createOutline(size, layoutDirection, this)
            drawOutline(outline, color = outlineColor, style = Stroke(width = strokePx))
        }
}

@Composable
fun Modifier.nvDotCanvas(spacing: Dp = 20.dp, dotRadius: Dp = 1.dp): Modifier {
    val bgColor = Nv.bg
    val dotColor = Nv.canvasDot
    return this
        .background(bgColor)
        .drawBehind {
            val stepPx = spacing.toPx().coerceAtLeast(1f)
            val radiusPx = dotRadius.toPx().coerceAtLeast(0.5f)
            var y = stepPx / 2f
            while (y < size.height) {
                var x = stepPx / 2f
                while (x < size.width) {
                    drawCircle(color = dotColor, radius = radiusPx, center = Offset(x, y))
                    x += stepPx
                }
                y += stepPx
            }
        }
}

internal fun Modifier.nvLayeredShadow(shape: Shape, layers: List<V4ShadowLayer>): Modifier {
    var acc = this
    for (layer in layers) {
        if (layer.blur > 0f) {
            acc = acc.dropShadow(
                shape = shape,
                shadow = Shadow(
                    radius = layer.blur.dp,
                    color = Color(layer.color),
                    offset = DpOffset(layer.offsetX.dp, layer.offsetY.dp),
                ),
            )
        }
    }
    return acc
}

@Composable
internal fun nvPanelShadows(): List<V4ShadowLayer> = if (Nv.dark) NomiV4Shadows.panelDark else NomiV4Shadows.panelLight

@Composable
internal fun nvFloatShadows(): List<V4ShadowLayer> = if (Nv.dark) NomiV4Shadows.floatDark else NomiV4Shadows.floatLight

internal val NvTopBarHeight = NomiV4Layout.topbarH.dp
internal val NvShellInset = NomiV4Layout.shellInset.dp
internal val NvSpineWidth = NomiV4Layout.spineW.dp
internal val NvRailWidth = NomiV4Layout.railW.dp
val NvTouchFloor = 44.dp

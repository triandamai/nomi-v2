package ai.nomi.designsystem.theme

import ai.nomi.designsystem.generated.NomiV4Aura
import ai.nomi.designsystem.generated.NomiV4Colors
import ai.nomi.designsystem.generated.NomiV4Layout
import ai.nomi.designsystem.generated.NomiV4Motion
import ai.nomi.designsystem.generated.NomiV4Radius
import ai.nomi.designsystem.generated.NomiV4Shadows
import ai.nomi.designsystem.generated.NomiV4Type
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private fun channelLum(argb: Long, shift: Int): Double {
    val srgb = ((argb shr shift) and 0xFFL).toDouble() / 255.0
    return if (srgb <= 0.03928) srgb / 12.92 else ((srgb + 0.055) / 1.055).pow(2.4)
}

private fun luminance(argb: Long): Double =
    0.2126 * channelLum(argb, 16) + 0.7152 * channelLum(argb, 8) + 0.0722 * channelLum(argb, 0)

private fun contrast(fg: Long, bg: Long): Double {
    val l1 = luminance(fg)
    val l2 = luminance(bg)
    return (max(l1, l2) + 0.05) / (min(l1, l2) + 0.05)
}

class NomiV4TokensTest {
    @Test
    fun darkSchemeMeetsContrastAndSurfaceHierarchy() {
        val c = NomiV4Colors.dark
        assertTrue(contrast(c.text, c.bg) >= 12.0, "dark text/bg contrast")
        assertTrue(contrast(c.text, c.surface) >= 10.0, "dark text/surface contrast")
        assertTrue(contrast(c.text2, c.surface) >= 4.5, "dark text2/surface AA contrast")
        assertTrue(contrast(c.accent, c.surface) >= 3.0, "dark accent/surface UI contrast")
        assertTrue(contrast(c.accentInk, c.accent) >= 4.5, "dark accentInk/accent AA contrast")
        assertTrue(contrast(c.accentText, c.surface) >= 4.5, "dark accentText/surface AA contrast")
        assertTrue(contrast(c.warnBadgeInk, c.warnBadgeBg) >= 4.5, "dark warn badge AA contrast")
    }

    @Test
    fun lightSchemeUsesPureWhiteSurfaceAndMeetsContrast() {
        val c = NomiV4Colors.light
        assertEquals(0xFFFFFFFFL, c.surface)
        assertEquals(0xFFFFFFFFL, c.elevated)
        assertTrue(contrast(c.text, c.bg) >= 12.0, "light text/bg contrast")
        assertTrue(contrast(c.text, c.surface) >= 12.0, "light text/surface contrast")
        assertTrue(contrast(c.text2, c.surface) >= 4.5, "light text2/surface AA contrast")
        assertTrue(contrast(c.accent, c.surface) >= 3.0, "light accent/surface UI contrast")
        assertTrue(contrast(c.accentInk, c.accent) >= 4.0, "light accentInk/accent contrast")
        assertTrue(contrast(c.accentText, c.surface) >= 4.5, "light accentText/surface AA contrast")
        assertTrue(contrast(c.warnBadgeInk, c.warnBadgeBg) >= 3.0, "light warn badge contrast")
    }

    @Test
    fun radiiTypeMotionAuraLayoutAndShadowsMatchSpec() {
        assertEquals(6f, NomiV4Radius.xs)
        assertEquals(8f, NomiV4Radius.sm)
        assertEquals(10f, NomiV4Radius.md)
        assertEquals(14f, NomiV4Radius.lg)
        assertEquals(18f, NomiV4Radius.xl)
        assertEquals(22f, NomiV4Radius.composerMobile)
        assertEquals(14f, NomiV4Type.bodyDesktop)
        assertEquals(14.5f, NomiV4Type.bodyMobile)
        assertEquals(16f, NomiV4Type.inputMobile)
        assertEquals(120, NomiV4Motion.fastMs)
        assertEquals(400, NomiV4Motion.sheetMs)
        assertEquals(5, NomiV4Aura.activeStops.size)
        assertEquals(54, NomiV4Layout.spineW)
        assertEquals(256, NomiV4Layout.railW)
        assertEquals(52, NomiV4Layout.topbarH)
        assertEquals(3, NomiV4Shadows.panelDark.size)
        assertEquals(3, NomiV4Shadows.panelLight.size)
    }
}

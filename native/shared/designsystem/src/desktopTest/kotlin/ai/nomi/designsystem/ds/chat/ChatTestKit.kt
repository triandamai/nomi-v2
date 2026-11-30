package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.generated.NomiPenColors
import ai.nomi.designsystem.icon.IconGlyph
import ai.nomi.designsystem.icon.IconTint
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.ClipboardManager
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

internal val light = NomiPenColors.light
internal fun c(argb: Long) = Color(argb)

internal fun hasRole(role: Role) = SemanticsMatcher.expectValue(SemanticsProperties.Role, role)

/** The node draws this glyph (the web's `svg.lucide-check`). */
internal fun hasGlyph(glyph: NomiGlyph) = SemanticsMatcher("draws that glyph") { IconGlyph in it.config && it.config[IconGlyph] === glyph }

/** The node draws that glyph in that colour. */
internal fun hasGlyph(glyph: NomiGlyph, tint: Color) = hasGlyph(glyph) and SemanticsMatcher("in that colour") { IconTint in it.config && it.config[IconTint] == tint }

private val DefaultWidth = 480.dp

/** In-memory clipboard so desktop tests do not depend on a system/X11 clipboard (unavailable on headless Linux CI). */
@Suppress("DEPRECATION")
private class FakeClipboardManager : ClipboardManager {
    private var current: AnnotatedString? = null
    override fun setText(annotatedString: AnnotatedString) {
        current = annotatedString
    }
    override fun getText(): AnnotatedString? = current
    override fun hasText(): Boolean = !current.isNullOrEmpty()
}

/**
 * The test bed every chat test shares: the pen theme on the page ground, with the theme's two families captured. Motion is
 * reduced so nothing loops forever under the test clock (the crew at work, a spinner).
 */
internal class ChatHarness(val rule: ComposeContentTestRule) {
    lateinit var mono: FontFamily
    lateinit var sans: FontFamily
    @Suppress("DEPRECATION")
    val clipboard: ClipboardManager = FakeClipboardManager()

    @Suppress("DEPRECATION")
    fun show(width: Dp = DefaultWidth, dark: Boolean = false, coarsePointer: Boolean = false, content: @Composable () -> Unit) = rule.setContent {
        CompositionLocalProvider(LocalClipboardManager provides clipboard) {
            NomiTheme(dark = dark, coarsePointer = coarsePointer, reducedMotion = true) {
                mono = NomiTheme.families.mono
                sans = NomiTheme.families.sans
                Box(Modifier.background(Ds.bg).padding(8.dp).width(width)) { content() }
            }
        }
    }
}

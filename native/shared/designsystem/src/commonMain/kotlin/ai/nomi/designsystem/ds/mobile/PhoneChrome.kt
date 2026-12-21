package ai.nomi.designsystem.ds.mobile

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsSheetOption
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.tabular
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// Phone chrome (frontend-new `ds/chrome/{TabBar,LargeTitle,PhoneBackBar,ThemePickerButton}.svelte`), in dp (1 Tailwind unit = 4).
private val TabBarSide = 12.dp
private val TabBarTop = 7.dp
private val TabHeight = 42.dp
private val TabGap = 3.dp
private val TabPadY = 2.dp
private val TabGlyph = 22.dp
private val TabBadgeHeight = 15.dp
private val TabBadgePadX = 4.dp
private val TabBadgeOffsetX = 8.dp
private val TabBadgeOffsetY = (-4).dp
private const val TAB_BADGE_MAX = 99
private val TitlePadStart = 20.dp
private val TitlePadTop = 4.dp
private val TitlePadBottom = 10.dp
private val TitleGap = 12.dp
private val BackBarHeight = 48.dp
private val BackBarSide = 8.dp
private val BackBarGap = 4.dp
private val BackTargetHeight = 44.dp
private val BackPadStart = 4.dp
private val BackPadEnd = 8.dp
private val BackGap = 2.dp
private val BackGlyph = 24.dp
private val BackRing = 2.dp
private val BackRingOffset = 1.dp
private val TabRing = 2.dp
private val TabRingOffset = (-2).dp
private const val FILL = 1f
private const val BACK_CHEVRON_STROKE = 1.5f

/** The web's `strokeWidth={1.5}` chevron. */
private val BackChevron = NomiGlyph(Lucide.ChevronLeft.strokes, BACK_CHEVRON_STROKE)

// Native has no i18n layer; the comment names the frontend-new/messages/en.json key each string copies.
private const val THEME_LABEL = "Theme" // account_theme
private const val THEME_SYSTEM = "System" // theme_system
private const val THEME_LIGHT = "Light" // theme_light
private const val THEME_DARK = "Dark" // theme_dark
/** Below this width every screen is a phone's (the web's PHONE query: `max-width: 767px`). */
val PhoneBreakpoint = 768.dp

/** The app window's width, which decides the phone layout; null reads the platform's window (screenshots give theirs). */
val LocalWindowWidth = staticCompositionLocalOf<Dp?> { null }

/** The window's width: [LocalWindowWidth] when set, else the platform window's. */
@Composable
fun windowWidth(): Dp = LocalWindowWidth.current ?: with(LocalDensity.current) { LocalWindowInfo.current.containerSize.width.toDp() }

/**
 * Whether screens draw as a phone's: a window narrower than [PhoneBreakpoint], whatever the pointer (a tablet gets the desktop shell). One rule for the
 * shell and every screen; a coarse pointer only sizes touch targets.
 */
@Composable
fun isPhoneLayout(): Boolean = windowWidth() < PhoneBreakpoint

const val THEME_MODE_SYSTEM = "system"
const val THEME_MODE_LIGHT = "light"
const val THEME_MODE_DARK = "dark"

/** One tab of the [TabBar]; [key] tells it from the others in [onSelect]. */
data class Tab(val key: Any, val label: String, val icon: NomiGlyph, val current: Boolean = false, val badge: Int = 0)

/**
 * A phone's way around the app: 50 tall on the ground over a top stroke, five equal tabs, each its 22 icon over its name at 10,
 * 3 apart; text-3, the current one text and 600. Room for the home indicator under it.
 */
@Composable
fun TabBar(label: String, tabs: List<Tab>, onSelect: (Tab) -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().background(Ds.bg).navigationBarsPadding().semantics { contentDescription = label }) {
        DsRule()
        DsHitArea {
            Row(Modifier.fillMaxWidth().padding(start = TabBarSide, end = TabBarSide, top = TabBarTop)) {
                tabs.forEach { tab -> TabItem(tab, onSelect) }
            }
        }
    }
}

@Composable
private fun RowScope.TabItem(tab: Tab, onSelect: (Tab) -> Unit) {
    val tint = if (tab.current) Ds.text else Ds.text3
    var focused by remember { mutableStateOf(false) }
    Column(
        Modifier
            .weight(FILL)
            .heightIn(min = targetHeight(TabHeight))
            .dsFocusRing(focused, DsShapes.xs, Ds.focus, TabRing, TabRingOffset)
            .onFocusChanged { focused = it.isFocused }
            .selectable(tab.current, role = Role.Tab) { onSelect(tab) }
            .padding(vertical = TabPadY),
        verticalArrangement = Arrangement.spacedBy(TabGap),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(contentAlignment = Alignment.Center) {
            DsIcon(tab.icon, TabGlyph, tint)
            if (tab.badge > 0) {
                val countText = if (tab.badge > TAB_BADGE_MAX) "$TAB_BADGE_MAX+" else tab.badge.toString()
                Box(
                    Modifier
                        .align(Alignment.TopEnd)
                        .offset(x = TabBadgeOffsetX, y = TabBadgeOffsetY)
                        .height(TabBadgeHeight)
                        .widthIn(min = TabBadgeHeight)
                        .clip(NvShapes.pill)
                        .background(Nv.accent, NvShapes.pill)
                        .padding(horizontal = TabBadgePadX)
                        .semantics { contentDescription = "${tab.badge} unread" },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = countText,
                        style = TextStyle(
                            fontFamily = NomiTheme.families.sans,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 9.5.sp,
                            lineHeight = 11.sp,
                            color = Nv.accentInk,
                        ).tabular(),
                        maxLines = 1,
                        softWrap = false,
                    )
                }
            }
        }
        DsText(tab.label, Ds.micro.copy(fontFamily = NomiTheme.families.sans), tint, singleLine = true, weight = if (tab.current) FontWeight.SemiBold else null)
    }
}

/** A phone tab's name, 32 at 600 with -0.6 tracking, padded [4,20,10,20]; [trailing] sits at its end (an action, where a tab has one). */
@Composable
fun LargeTitle(title: String, modifier: Modifier = Modifier, trailing: (@Composable () -> Unit)? = null) {
    Row(
        modifier.fillMaxWidth().padding(start = TitlePadStart, end = TitlePadStart, top = TitlePadTop, bottom = TitlePadBottom),
        horizontalArrangement = Arrangement.spacedBy(TitleGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsText(title, Ds.phoneLarge, Ds.text, Modifier.weight(FILL).semantics { heading() })
        trailing?.invoke()
    }
}

/** The way back on a pushed screen: 48 high, padded [0,8], "‹ You" at 16 with the 24 chevron, and the screen's own action at the end. */
@Composable
fun PhoneBackBar(label: String, onBack: () -> Unit, modifier: Modifier = Modifier, trailing: (@Composable () -> Unit)? = null) {
    var focused by remember { mutableStateOf(false) }
    Row(
        modifier.fillMaxWidth().height(BackBarHeight).padding(horizontal = BackBarSide),
        horizontalArrangement = Arrangement.spacedBy(BackBarGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            Modifier
                .heightIn(min = targetHeight(BackTargetHeight))
                .dsFocusRing(focused, DsShapes.full, Ds.focus, BackRing, BackRingOffset)
                .clip(DsShapes.full)
                .onFocusChanged { focused = it.isFocused }
                .clickable(role = Role.Button, onClick = onBack)
                .padding(start = BackPadStart, end = BackPadEnd),
            horizontalArrangement = Arrangement.spacedBy(BackGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsIcon(BackChevron, BackGlyph, Ds.text)
            DsText(label, Ds.phone, Ds.text, singleLine = true)
        }
        Spacer(Modifier.weight(FILL))
        trailing?.invoke()
    }
}

private class ThemeChoice(val mode: String, val label: String, val icon: NomiGlyph)

private val ThemeChoices = listOf(
    ThemeChoice(THEME_MODE_SYSTEM, THEME_SYSTEM, Lucide.Monitor),
    ThemeChoice(THEME_MODE_LIGHT, THEME_LIGHT, Lucide.Sun),
    ThemeChoice(THEME_MODE_DARK, THEME_DARK, Lucide.Moon),
)

/**
 * A ghost icon button named "Theme" that opens a phone bottom sheet with the theme's three-way switch (System, Light, Dark). [mode]
 * is `system`, `light` or `dark`; picking one reports it and closes the sheet.
 */
@Composable
fun ThemePickerButton(
    mode: String,
    onSelectMode: (String) -> Unit,
    modifier: Modifier = Modifier,
    variant: DsIconButtonVariant = DsIconButtonVariant.Ghost,
) {
    var open by remember { mutableStateOf(false) }
    val icon = when (mode) {
        THEME_MODE_DARK -> Lucide.Moon
        THEME_MODE_LIGHT -> Lucide.Sun
        else -> Lucide.SunMoon
    }
    DsIconButton(icon, THEME_LABEL, { open = true }, modifier, variant = variant)
    DsBottomSheet(open, { open = false }, THEME_LABEL) {
        ThemeChoices.forEach { choice ->
            DsSheetOption(choice.label, { onSelectMode(choice.mode); open = false }, icon = choice.icon, chosen = choice.mode == mode)
        }
    }
}

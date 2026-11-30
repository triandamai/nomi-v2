package ai.nomi.designsystem.layout

import ai.nomi.designsystem.brand.NomiPageTitle
import ai.nomi.designsystem.ds.mobile.LargeTitle
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/** Spacing steps shared by the app's screens (multiples of the 4dp grid). */
object NomiSpacing {
    val ExtraSmall = 4.dp
    val Small = 8.dp
    val Medium = 12.dp
    val Large = 16.dp
    val ExtraLarge = 24.dp
}

/** Fills the weight left over in a row or column. */
private const val FILL = 1f

/** The list and account pages' column (`.list-page`). */
private val PageMaxWidth = 880.dp
private val PagePaddingH = 20.dp
/** Above a page's title: the web's 28px on its own, less under the phone's top bar. */
val PageTopPadding = 28.dp
val PageTopUnderBar = 8.dp

/** How far a page's title sits below the top of its area, set by the shell around the pages. */
val LocalNomiPageTopPadding = staticCompositionLocalOf { PageTopPadding }
private val PageGap = 20.dp

/**
 * A full screen on the theme's page ground, inside the safe drawing area: the display-size page title (with optional
 * [actions] beside it) above [content], in a centred column like the web's list pages.
 */
@Composable
fun NomiPage(
    title: String,
    modifier: Modifier = Modifier,
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable ColumnScope.() -> Unit,
) {
    Box(modifier.fillMaxSize().background(NomiTheme.extendedColors.ground).safeDrawingPadding(), contentAlignment = Alignment.TopCenter) {
        Column(
            Modifier.widthIn(max = PageMaxWidth).fillMaxSize().padding(start = PagePaddingH, end = PagePaddingH, top = LocalNomiPageTopPadding.current),
            verticalArrangement = Arrangement.spacedBy(PageGap),
        ) {
            if (title.isNotEmpty()) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(NomiSpacing.Small)) {
                    NomiPageTitle(title, Modifier.weight(FILL))
                    actions()
                }
            }
            content()
        }
    }
}

/** No extra space above the content that follows a phone's large title. */
private val PhoneContentTop = 0.dp

/**
 * A top-level tab's page. On a desktop it is a [NomiPage]; on a phone the title is the tab's [LargeTitle] (under the
 * status bar, [actions] at its end) and [content] follows in the same column.
 */
@Composable
fun NomiTabPage(
    title: String,
    modifier: Modifier = Modifier,
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable ColumnScope.() -> Unit,
) {
    if (!isPhoneLayout()) {
        NomiPage(title, modifier, actions, content)
        return
    }
    Column(modifier.fillMaxSize().background(NomiTheme.extendedColors.ground).statusBarsPadding()) {
        LargeTitle(title, trailing = { Row(verticalAlignment = Alignment.CenterVertically) { actions() } })
        CompositionLocalProvider(LocalNomiPageTopPadding provides PhoneContentTop) {
            NomiPage("", Modifier.weight(FILL), content = content)
        }
    }
}

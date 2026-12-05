package ai.nomi.designsystem.ds

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorCategory
import ai.nomi.core.AppErrorEvent
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

const val APP_ERROR_SHEET_TAG = "app-error-sheet"

private val SheetGap = 14.dp
private val BadgeSize = 44.dp
private val BadgeIcon = 22.dp
private val BoxPad = 12.dp
private val ButtonHeight = 44.dp
private val ButtonGap = 10.dp
private val SmallIcon = 14.dp
private val SheetHairline = 1.dp

private fun AppErrorCategory.icon(): NomiGlyph = when (this) {
    AppErrorCategory.Clock -> Lucide.Clock
    AppErrorCategory.Security -> Lucide.Shield
    AppErrorCategory.Network -> Lucide.Wifi
    AppErrorCategory.Auth -> Lucide.Lock
    AppErrorCategory.Server -> Lucide.CircleAlert
    AppErrorCategory.Storage -> Lucide.Database
    AppErrorCategory.Generic -> Lucide.Alert
}

/**
 * Overlay bottom sheet informing the user what happened, how to fix it, and optional technical
 * details (plus a one-tap retry button when the failing action is retryable).
 */
@Composable
fun AppErrorBottomSheet(
    event: AppErrorEvent?,
    onDismiss: () -> Unit,
) {
    val error = event?.error
    DsBottomSheet(
        open = error != null,
        onDismiss = onDismiss,
        title = error?.title.orEmpty(),
        subtitle = error?.code,
    ) {
        if (error != null) {
            AppErrorSheetBody(
                error = error,
                onRetry = event.onRetry?.let { retry ->
                    {
                        onDismiss()
                        retry()
                    }
                },
                onDismiss = onDismiss,
            )
        }
    }
}

/** Inner content of [AppErrorBottomSheet], also reusable directly in tests/previews. */
@Composable
fun AppErrorSheetBody(
    error: AppError,
    onDismiss: () -> Unit,
    onRetry: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    var showDetails by remember(error) { mutableStateOf(false) }
    val tint = if (error.category == AppErrorCategory.Clock || error.category == AppErrorCategory.Network) Ds.warning else Ds.danger
    val tintBg = if (error.category == AppErrorCategory.Clock || error.category == AppErrorCategory.Network) Ds.warningBg else Ds.dangerBg

    Column(
        modifier
            .fillMaxWidth()
            .testTag(APP_ERROR_SHEET_TAG)
            .semantics { liveRegion = LiveRegionMode.Polite },
        verticalArrangement = Arrangement.spacedBy(SheetGap),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(BoxPad),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier.size(BadgeSize).clip(CircleShape).background(tintBg),
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(error.category.icon(), BadgeIcon, tint)
            }
            Text(error.message, style = Ds.body, color = Ds.text, modifier = Modifier.weight(1f))
        }

        Column(
            Modifier
                .fillMaxWidth()
                .clip(DsShapes.md)
                .background(Ds.surface2)
                .border(SheetHairline, Ds.border, DsShapes.md)
                .padding(BoxPad),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text("WHAT YOU CAN DO", style = Ds.labelCaps, color = Ds.text3)
            Text(error.hint, style = Ds.ui, color = Ds.text2)
        }

        if (!error.technicalDetails.isNullOrBlank()) {
            Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Row(
                    Modifier
                        .clip(DsShapes.xs)
                        .clickable(role = Role.Button, onClick = { showDetails = !showDetails })
                        .padding(vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        if (showDetails) "Hide technical details" else "Show technical details",
                        style = Ds.caption,
                        color = Ds.text3,
                    )
                    DsIcon(if (showDetails) Lucide.ChevronUp else Lucide.ChevronDown, SmallIcon, Ds.text3)
                }
                AnimatedVisibility(
                    visible = showDetails,
                    enter = expandVertically() + fadeIn(),
                    exit = shrinkVertically() + fadeOut(),
                ) {
                    Text(
                        error.technicalDetails.orEmpty(),
                        style = Ds.mono,
                        color = Ds.text2,
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(DsShapes.sm)
                            .background(Ds.bg)
                            .border(SheetHairline, Ds.border, DsShapes.sm)
                            .padding(BoxPad),
                    )
                }
            }
        }

        Row(
            Modifier.fillMaxWidth().padding(top = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(ButtonGap),
        ) {
            Box(
                Modifier
                    .weight(1f)
                    .height(ButtonHeight)
                    .clip(DsShapes.sm)
                    .background(Ds.surface)
                    .border(SheetHairline, Ds.borderStrong, DsShapes.sm)
                    .clickable(role = Role.Button, onClick = onDismiss),
                contentAlignment = Alignment.Center,
            ) {
                Text("Dismiss", style = Ds.title, color = Ds.text)
            }
            if (onRetry != null) {
                Row(
                    Modifier
                        .weight(1f)
                        .height(ButtonHeight)
                        .clip(DsShapes.sm)
                        .background(Ds.accent)
                        .clickable(role = Role.Button, onClick = onRetry),
                    horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.Refresh, SmallIcon, Ds.accentInk)
                    Text("Try again", style = Ds.title, color = Ds.accentInk)
                }
            }
        }
    }
}

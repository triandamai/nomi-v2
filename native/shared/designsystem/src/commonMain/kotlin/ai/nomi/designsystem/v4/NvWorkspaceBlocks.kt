package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.generated.NomiV4Layout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.icon.NomiIcons
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun NvProjectCard(
    name: String,
    statusLabel: String,
    statusTone: NvBadgeTone,
    meta: String,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
    description: String? = null,
    host: String? = null,
    mascot: Crew = Crew.Koda,
    onExport: (() -> Unit)? = null,
    onMenu: (() -> Unit)? = null,
) {
    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        val compact = maxWidth <= 440.dp
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true),
        ) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().heightIn(min = 38.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    Row(
                        modifier = Modifier.weight(1f),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Mascot(agent = mascot, size = 20.dp, working = false)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                            Text(
                                text = name,
                                style = NvType.title,
                                color = Nv.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (!host.isNullOrEmpty()) {
                                Text(
                                    text = host,
                                    style = NvType.meta,
                                    color = Nv.text3,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }

                    Row(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        NvBadge(label = statusLabel, tone = statusTone, dot = true)
                        if (onMenu != null) {
                            Box(
                                modifier = Modifier
                                    .size(if (compact || NomiTheme.coarsePointer) 36.dp else 28.dp)
                                    .clip(NvShapes.sm)
                                    .clickable(role = Role.Button, onClick = onMenu)
                                    .semantics { contentDescription = "Project options" },
                                contentAlignment = Alignment.Center,
                            ) {
                                DsIcon(Lucide.Ellipsis, 14.dp, Nv.text2)
                            }
                        }
                    }
                }

                if (!description.isNullOrEmpty()) {
                    Text(
                        text = description,
                        style = NvType.body,
                        color = Nv.text2,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Text(
                    text = meta,
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                )
            }

            HorizontalDivider(thickness = 1.dp, color = Nv.border)

            if (compact) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (onExport != null) {
                        NvButton(
                            label = "Export",
                            onClick = onExport,
                            modifier = Modifier.weight(1f),
                            variant = NvButtonVariant.Ghost,
                            size = NvButtonSize.Md,
                            fullWidth = true,
                            leadingIcon = Lucide.Download,
                        )
                    }
                    NvButton(
                        label = "Open workspace",
                        onClick = onOpen,
                        modifier = Modifier.weight(1f),
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Md,
                        fullWidth = true,
                        trailingIcon = Lucide.ArrowUpRight,
                    )
                }
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (onExport != null) {
                        NvButton(
                            label = "Export",
                            onClick = onExport,
                            variant = NvButtonVariant.Ghost,
                            size = NvButtonSize.Sm,
                            leadingIcon = Lucide.Download,
                        )
                    }
                    NvButton(
                        label = "Open workspace",
                        onClick = onOpen,
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Sm,
                        trailingIcon = Lucide.ArrowUpRight,
                    )
                }
            }
        }
    }
}

@Composable
fun NvPreviewBar(
    tabs: List<NvSegment>,
    selectedTab: String,
    onSelectTab: (String) -> Unit,
    modifier: Modifier = Modifier,
    publishLabel: String = "Publish",
    onPublish: (() -> Unit)? = null,
    publishEnabled: Boolean = true,
    onBack: (() -> Unit)? = null,
    title: String? = null,
    subtitle: String? = null,
    onTools: (() -> Unit)? = null,
    onToggleConsole: (() -> Unit)? = null,
    consoleOpen: Boolean = false,
    consoleErrors: Int = 0,
) {
    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        val compact = maxWidth < 560.dp || isPhoneLayout()
        val barShape = RoundedCornerShape(12.dp)

        if (compact) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .nvCardSurface(shape = barShape, fill = Nv.bg, borderColor = Nv.border, showSpecular = false)
                    .padding(start = 10.dp, end = 10.dp, top = 8.dp, bottom = 10.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(
                        modifier = Modifier.weight(1f),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (onBack != null) {
                            Box(
                                modifier = Modifier
                                    .size(36.dp)
                                    .clip(NvShapes.sm)
                                    .clickable(role = Role.Button, onClick = onBack)
                                    .semantics { contentDescription = "Back" },
                                contentAlignment = Alignment.Center,
                            ) {
                                DsIcon(Lucide.ChevronLeft, 18.dp, Nv.text2)
                            }
                        }
                        Mascot(agent = Crew.Koda, size = 20.dp, working = false)
                        if (!title.isNullOrEmpty() || !subtitle.isNullOrEmpty()) {
                            Column(modifier = Modifier.weight(1f)) {
                                if (!title.isNullOrEmpty()) {
                                    Text(
                                        text = title,
                                        style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                        color = Nv.text,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                if (!subtitle.isNullOrEmpty()) {
                                    Text(
                                        text = subtitle,
                                        style = NvType.meta.copy(fontSize = 11.sp),
                                        color = Nv.text3,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }
                    }

                    Row(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (onTools != null) {
                            NvBarIconButton(
                                glyph = NomiIcons.Apps,
                                contentDescription = "Workspace tools",
                                onClick = onTools,
                                size = 34.dp,
                            )
                        }
                        if (onPublish != null) {
                            NvButton(
                                label = publishLabel,
                                onClick = onPublish,
                                variant = NvButtonVariant.Primary,
                                size = NvButtonSize.Sm,
                                enabled = publishEnabled,
                                leadingIcon = Lucide.Rocket,
                            )
                        }
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    NvSegmented(
                        items = tabs,
                        selectedId = selectedTab,
                        onSelect = onSelectTab,
                        modifier = Modifier.weight(1f),
                    )
                    if (onToggleConsole != null) {
                        NvConsoleToggleButton(
                            open = consoleOpen,
                            errorCount = consoleErrors,
                            onClick = onToggleConsole,
                            size = 36.dp,
                        )
                    }
                }
            }
        } else {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(NomiV4Layout.topbarH.dp)
                    .nvCardSurface(shape = barShape, fill = Nv.bg, borderColor = Nv.border, showSpecular = false)
                    .padding(horizontal = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (onBack != null) {
                    Box(
                        modifier = Modifier
                            .size(30.dp)
                            .clip(NvShapes.sm)
                            .clickable(role = Role.Button, onClick = onBack)
                            .semantics { contentDescription = "Back" },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(Lucide.ChevronLeft, 16.dp, Nv.text2)
                    }
                }
                if (!title.isNullOrEmpty()) {
                    Column(verticalArrangement = Arrangement.spacedBy(0.dp)) {
                        Text(
                            text = title,
                            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                            color = Nv.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        if (!subtitle.isNullOrEmpty()) {
                            Text(
                                text = subtitle,
                                style = NvType.meta.copy(fontSize = 11.sp),
                                color = Nv.text3,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
                NvSegmented(
                    items = tabs,
                    selectedId = selectedTab,
                    onSelect = onSelectTab,
                    modifier = Modifier.width((tabs.size * 96).dp.coerceIn(160.dp, 320.dp)),
                )
                Spacer(modifier = Modifier.weight(1f))
                if (onToggleConsole != null) {
                    NvConsoleToggleButton(
                        open = consoleOpen,
                        errorCount = consoleErrors,
                        onClick = onToggleConsole,
                        size = 30.dp,
                    )
                }
                if (onTools != null) {
                    NvBarIconButton(
                        glyph = NomiIcons.Apps,
                        contentDescription = "Workspace tools",
                        onClick = onTools,
                        size = 30.dp,
                    )
                }
                if (onPublish != null) {
                    NvButton(
                        label = publishLabel,
                        onClick = onPublish,
                        variant = NvButtonVariant.Primary,
                        size = NvButtonSize.Sm,
                        enabled = publishEnabled,
                        leadingIcon = Lucide.Rocket,
                    )
                }
            }
        }
    }
}

@Composable
private fun NvBarIconButton(
    glyph: NomiGlyph,
    contentDescription: String,
    onClick: () -> Unit,
    size: androidx.compose.ui.unit.Dp,
) {
    Box(
        modifier = Modifier
            .size(size)
            .clip(NvShapes.sm)
            .background(Nv.surface)
            .border(1.dp, Nv.border, NvShapes.sm)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { this.contentDescription = contentDescription },
        contentAlignment = Alignment.Center,
    ) {
        DsIcon(glyph, 14.dp, Nv.text2)
    }
}

@Composable
private fun NvConsoleToggleButton(
    open: Boolean,
    errorCount: Int,
    onClick: () -> Unit,
    size: androidx.compose.ui.unit.Dp,
) {
    val dotColor = when {
        errorCount > 0 -> Nv.danger
        open -> Nv.accent
        else -> null
    }
    Box(
        modifier = Modifier
            .size(size)
            .clip(RoundedCornerShape(9.dp))
            .background(if (open) Nv.surface2 else Nv.surface)
            .border(1.dp, if (open) Nv.borderStrong else Nv.border, RoundedCornerShape(9.dp))
            .semantics { stateDescription = if (open) "Open" else "Closed" }
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = "Toggle console" },
        contentAlignment = Alignment.Center,
    ) {
        DsIcon(Lucide.Terminal, 14.dp, if (open) Nv.text else Nv.text2)
        if (dotColor != null) {
            Box(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = 5.dp, end = 5.dp)
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(dotColor),
            )
        }
    }
}

@Composable
fun NvMilestoneCard(
    version: String,
    title: String,
    meta: String,
    modifier: Modifier = Modifier,
    current: Boolean = false,
    onRestore: (() -> Unit)? = null,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .nvCardSurface(shape = RoundedCornerShape(12.dp), fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .padding(horizontal = 12.dp, vertical = 11.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(5.dp))
                    .background(Nv.surface2)
                    .padding(horizontal = 6.dp, vertical = 2.dp),
            ) {
                Text(
                    text = version,
                    style = NvType.meta.tabular().copy(fontSize = 11.sp, fontWeight = FontWeight.Bold),
                    color = Nv.text,
                )
            }
            Text(
                text = title,
                style = NvType.control.copy(fontWeight = FontWeight.Medium),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (current) {
                NvBadge(label = "Current", tone = NvBadgeTone.Accent)
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = meta,
                style = NvType.meta.tabular(),
                color = Nv.text3,
            )
            if (onRestore != null) {
                Row(
                    modifier = Modifier
                        .heightIn(min = if (NomiTheme.coarsePointer) 36.dp else 24.dp)
                        .clip(NvShapes.xs)
                        .clickable(role = Role.Button, onClick = onRestore)
                        .padding(horizontal = 6.dp, vertical = 2.dp),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.RotateCcw, 12.dp, Nv.text2)
                    Text(
                        text = "Restore",
                        style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                        color = Nv.text2,
                    )
                }
            }
        }
    }
}

@Composable
fun NvBuildConsole(
    lines: List<String>,
    expanded: Boolean,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
    errorCount: Int = 0,
    onClear: (() -> Unit)? = null,
) {
    val shape = RoundedCornerShape(12.dp)
    val enterAnim = if (NomiTheme.reducedMotion) {
        fadeIn(snap())
    } else {
        expandVertically(tween(durationMillis = NvMotion.baseMs, easing = NvMotion.easeOut), expandFrom = Alignment.Top) +
            fadeIn(tween(durationMillis = NvMotion.fastMs, easing = NvMotion.easeOut))
    }
    val exitAnim = if (NomiTheme.reducedMotion) {
        fadeOut(snap())
    } else {
        shrinkVertically(tween(durationMillis = NvMotion.baseMs, easing = NvMotion.easeOut), shrinkTowards = Alignment.Top) +
            fadeOut(tween(durationMillis = NvMotion.fastMs, easing = NvMotion.easeOut))
    }
    val statusText = when {
        errorCount == 0 -> "0 errors"
        errorCount == 1 -> "1 error"
        else -> "$errorCount errors"
    }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(Nv.rail)
            .border(1.dp, Nv.border, shape),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(34.dp)
                .semantics { stateDescription = if (expanded) "Expanded" else "Collapsed" }
                .clickable(role = Role.Button, onClick = onToggle)
                .padding(horizontal = 14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Terminal, 13.dp, Nv.text2)
                Text(
                    text = "Console",
                    style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                    color = Nv.text2,
                )
                Text(
                    text = statusText,
                    style = NvType.meta.tabular().copy(fontWeight = FontWeight.SemiBold),
                    color = if (errorCount > 0) Nv.danger else Nv.accentText,
                )
            }
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (expanded && onClear != null && lines.isNotEmpty()) {
                    Row(
                        modifier = Modifier
                            .clip(NvShapes.xs)
                            .clickable(role = Role.Button, onClick = onClear)
                            .padding(horizontal = 6.dp, vertical = 2.dp),
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(Lucide.Trash, 12.dp, Nv.text3)
                        Text(
                            text = "Clear",
                            style = NvType.meta,
                            color = Nv.text3,
                        )
                    }
                }
                DsIcon(if (expanded) Lucide.ChevronDown else Lucide.ChevronUp, 13.dp, Nv.text2)
            }
        }

        AnimatedVisibility(visible = expanded, enter = enterAnim, exit = exitAnim) {
            Column(modifier = Modifier.fillMaxWidth()) {
                HorizontalDivider(thickness = 1.dp, color = Nv.border)
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(140.dp)
                        .verticalScroll(rememberScrollState())
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    if (lines.isEmpty()) {
                        Text(
                            text = "No output yet.",
                            style = NvType.monoSm,
                            color = Nv.text3,
                        )
                    } else {
                        lines.forEach { line ->
                            val hasZeroErrors = line.contains("0 error", ignoreCase = true)
                            val lineColor = when {
                                !hasZeroErrors && (line.contains("error", ignoreCase = true) || line.contains("failed", ignoreCase = true)) -> Nv.danger
                                line.contains("cleanly", ignoreCase = true) || line.contains("listening", ignoreCase = true) || hasZeroErrors -> Nv.accentText
                                else -> Nv.text2
                            }
                            Text(
                                text = line,
                                style = NvType.monoSm.tabular(),
                                color = lineColor,
                            )
                        }
                    }
                }
            }
        }
    }
}

data class NvToolTile(
    val id: String,
    val label: String,
    val icon: NomiGlyph,
    val active: Boolean = false,
    val badge: Int = 0,
    val onClick: () -> Unit,
)

@Composable
fun NvToolsGridContent(
    tiles: List<NvToolTile>,
    modifier: Modifier = Modifier,
    onShare: (() -> Unit)? = null,
    onExport: (() -> Unit)? = null,
) {
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            tiles.chunked(3).forEach { rowTiles ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    rowTiles.forEach { tile ->
                        NvToolTileItem(tile = tile, modifier = Modifier.weight(1f))
                    }
                    repeat(3 - rowTiles.size) {
                        Spacer(modifier = Modifier.weight(1f))
                    }
                }
            }
        }

        if (onShare != null || onExport != null) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                if (onShare != null) {
                    NvButton(
                        label = "Share",
                        onClick = onShare,
                        modifier = Modifier.weight(1f),
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Md,
                        fullWidth = true,
                        leadingIcon = Lucide.Share,
                    )
                }
                if (onExport != null) {
                    NvButton(
                        label = "Export",
                        onClick = onExport,
                        modifier = Modifier.weight(1f),
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Md,
                        fullWidth = true,
                        leadingIcon = Lucide.Download,
                    )
                }
            }
        }
    }
}

@Composable
private fun NvToolTileItem(tile: NvToolTile, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(12.dp)
    val fill = if (tile.active) Nv.accentSoft else Nv.surface
    val edge = if (tile.active) Nv.accent else Nv.border
    val tint = if (tile.active) Nv.accentText else Nv.text2

    Box(
        modifier = modifier
            .height(62.dp)
            .clip(shape)
            .background(fill)
            .border(1.dp, edge, shape)
            .semantics { selected = tile.active }
            .clickable(role = Role.Button, onClick = tile.onClick)
            .padding(horizontal = 8.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            DsIcon(tile.icon, 18.dp, tint)
            Text(
                text = tile.label,
                style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                color = if (tile.active) Nv.accentText else Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (tile.badge > 0) {
            Box(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .offset(x = 2.dp, y = 4.dp)
                    .height(16.dp)
                    .widthIn(min = 16.dp)
                    .clip(NvShapes.pill)
                    .background(Nv.accent)
                    .padding(horizontal = 4.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = if (tile.badge > 99) "99+" else tile.badge.toString(),
                    style = NvType.meta.tabular().copy(fontSize = 9.5.sp, fontWeight = FontWeight.Bold, lineHeight = 10.sp),
                    color = Nv.accentInk,
                )
            }
        }
    }
}

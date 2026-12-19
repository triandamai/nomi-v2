package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

private val DesktopBreakpoint = 1024.dp
private val TabletBreakpoint = 768.dp

data class NvSpineItem(
    val id: String,
    val label: String,
    val icon: NomiGlyph,
    val badge: Int = 0,
    val selected: Boolean = false,
    val onClick: () -> Unit,
)

@Composable
fun NvAppShell(
    spineTop: List<NvSpineItem>,
    spineBottom: List<NvSpineItem>,
    railOpen: Boolean,
    onToggleRail: () -> Unit,
    modifier: Modifier = Modifier,
    brandSlot: (@Composable () -> Unit)? = null,
    railContent: (@Composable ColumnScope.() -> Unit)? = null,
    mobileBottomBar: (@Composable () -> Unit)? = null,
    content: @Composable BoxScope.() -> Unit,
) {
    val panelLayers = nvPanelShadows()
    val floatLayers = nvFloatShadows()

    BoxWithConstraints(modifier.fillMaxSize()) {
        when {
            maxWidth >= DesktopBreakpoint -> {
                Row(Modifier.fillMaxSize().background(Nv.rail)) {
                    NvSpine(
                        top = spineTop,
                        bottom = spineBottom,
                        brandSlot = brandSlot,
                        showToggle = railContent != null,
                        railOpen = railOpen,
                        onToggleRail = onToggleRail,
                    )
                    if (railContent != null) {
                        AnimatedVisibility(
                            visible = railOpen,
                            enter = if (NomiTheme.reducedMotion) {
                                EnterTransition.None
                            } else {
                                expandHorizontally(
                                    animationSpec = NvMotion.tween(NvMotion.baseMs, NvMotion.easeDrawer),
                                    expandFrom = Alignment.Start,
                                ) + fadeIn(NvMotion.tween(NvMotion.fastMs))
                            },
                            exit = if (NomiTheme.reducedMotion) {
                                ExitTransition.None
                            } else {
                                shrinkHorizontally(
                                    animationSpec = NvMotion.tween(NvMotion.baseMs, NvMotion.easeDrawer),
                                    shrinkTowards = Alignment.Start,
                                ) + fadeOut(NvMotion.tween(NvMotion.fastMs))
                            },
                        ) {
                            Column(
                                Modifier
                                    .width(NvRailWidth)
                                    .fillMaxHeight()
                                    .padding(top = NvShellInset, bottom = NvShellInset, end = 6.dp),
                                content = railContent,
                            )
                        }
                    }
                    val stageStartPad = if (railOpen && railContent != null) 0.dp else NvShellInset
                    Box(
                        Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .padding(
                                start = stageStartPad,
                                top = NvShellInset,
                                end = NvShellInset,
                                bottom = NvShellInset,
                            )
                            .nvLayeredShadow(NvShapes.lg, panelLayers)
                            .clip(NvShapes.lg)
                            .background(Nv.bg, NvShapes.lg)
                            .border(1.dp, Color(panelLayers.first().color), NvShapes.lg),
                        content = content,
                    )
                }
            }

            maxWidth >= TabletBreakpoint -> {
                Box(Modifier.fillMaxSize().background(Nv.rail)) {
                    Row(Modifier.fillMaxSize()) {
                        NvSpine(
                            top = spineTop,
                            bottom = spineBottom,
                            brandSlot = brandSlot,
                            showToggle = railContent != null,
                            railOpen = railOpen,
                            onToggleRail = onToggleRail,
                        )
                        Box(
                            Modifier
                                .weight(1f)
                                .fillMaxHeight()
                                .padding(NvShellInset)
                                .nvLayeredShadow(NvShapes.lg, panelLayers)
                                .clip(NvShapes.lg)
                                .background(Nv.bg, NvShapes.lg)
                                .border(1.dp, Color(panelLayers.first().color), NvShapes.lg),
                            content = content,
                        )
                    }
                    if (railOpen && railContent != null) {
                        val scrimInteraction = remember { MutableInteractionSource() }
                        Box(
                            Modifier
                                .fillMaxSize()
                                .padding(start = NvSpineWidth)
                                .background(Color.Black.copy(alpha = 0.36f))
                                .testTag("nv-rail-scrim")
                                .clickable(
                                    interactionSource = scrimInteraction,
                                    indication = null,
                                    onClick = onToggleRail,
                                ),
                        )
                        Row(
                            Modifier
                                .padding(start = NvSpineWidth)
                                .width(NvRailWidth)
                                .fillMaxHeight()
                                .nvLayeredShadow(NvShapes.lg, floatLayers)
                                .background(Nv.rail),
                        ) {
                            Column(
                                Modifier
                                    .weight(1f)
                                    .fillMaxHeight()
                                    .padding(vertical = NvShellInset, horizontal = 6.dp),
                                content = railContent,
                            )
                            Box(Modifier.width(1.dp).fillMaxHeight().background(Nv.borderStrong))
                        }
                    }
                }
            }

            else -> {
                Column(Modifier.fillMaxSize().background(Nv.bg)) {
                    Box(Modifier.weight(1f).fillMaxWidth(), content = content)
                    if (mobileBottomBar != null) {
                        Box(Modifier.fillMaxWidth()) {
                            mobileBottomBar()
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NvSpine(
    top: List<NvSpineItem>,
    bottom: List<NvSpineItem>,
    brandSlot: (@Composable () -> Unit)?,
    showToggle: Boolean,
    railOpen: Boolean,
    onToggleRail: () -> Unit,
) {
    Row(Modifier.width(NvSpineWidth).fillMaxHeight()) {
        Column(
            Modifier
                .weight(1f)
                .fillMaxHeight()
                .padding(vertical = 12.dp),
            verticalArrangement = Arrangement.SpaceBetween,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Column(
                verticalArrangement = Arrangement.spacedBy(6.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                if (brandSlot != null) {
                    Box(Modifier.padding(bottom = 6.dp), contentAlignment = Alignment.Center) {
                        brandSlot()
                    }
                }
                top.forEach { item -> NvSpineButton(item) }
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(6.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                if (showToggle) {
                    NvSpineIconButton(
                        icon = if (railOpen) Lucide.PanelLeft else Lucide.PanelLeftOpen,
                        label = if (railOpen) "Collapse sidebar" else "Expand sidebar",
                        selected = false,
                        badge = 0,
                        onClick = onToggleRail,
                    )
                }
                bottom.forEach { item -> NvSpineButton(item) }
            }
        }
        Box(Modifier.width(1.dp).fillMaxHeight().background(Nv.border))
    }
}

@Composable
private fun NvSpineButton(item: NvSpineItem) {
    NvSpineIconButton(
        icon = item.icon,
        label = item.label,
        selected = item.selected,
        badge = item.badge,
        onClick = item.onClick,
    )
}

@Composable
private fun NvSpineIconButton(
    icon: NomiGlyph,
    label: String,
    selected: Boolean,
    badge: Int,
    onClick: () -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }
    val side = if (NomiTheme.coarsePointer) NvTouchFloor else 36.dp
    val fill = when {
        selected -> Nv.surface2
        hovered -> Nv.surfaceHover
        else -> Color.Transparent
    }
    val tint = if (selected || hovered) Nv.text else Nv.text3

    Box(
        Modifier
            .size(side)
            .dsFocusRing(focused, NvShapes.sm, Nv.accent, 2.dp, offset = 2.dp)
            .clip(NvShapes.sm)
            .background(fill, NvShapes.sm)
            .then(if (selected) Modifier.border(1.dp, Nv.borderStrong, NvShapes.sm) else Modifier)
            .onFocusChanged { focused = it.isFocused }
            .selectable(
                selected = selected,
                interactionSource = interaction,
                indication = null,
                role = Role.Tab,
                onClick = onClick,
            )
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) {
        DsIcon(icon, 18.dp, tint)
        if (badge > 0) {
            Box(
                Modifier
                    .align(Alignment.TopEnd)
                    .offset(x = (-2).dp, y = 2.dp)
                    .clip(NvShapes.pill)
                    .background(Nv.warnBadgeBg, NvShapes.pill)
                    .padding(horizontal = 4.dp, vertical = 1.dp),
            ) {
                Text(
                    text = if (badge > 99) "99+" else badge.toString(),
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 10.sp,
                        lineHeight = 12.sp,
                        color = Nv.warnBadgeInk,
                    ).tabular(),
                )
            }
        }
    }
}

@Composable
fun NvTopBar(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    frosted: Boolean = true,
    onBack: (() -> Unit)? = null,
    backLabel: String = "Back",
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable RowScope.() -> Unit)? = null,
) {
    val bg = if (frosted) Nv.bg.copy(alpha = 0.90f) else Color.Transparent
    val backSize = if (isPhoneLayout() || NomiTheme.coarsePointer) NvTouchFloor else 36.dp

    Column(modifier.fillMaxWidth().background(bg)) {
        Row(
            Modifier
                .fillMaxWidth()
                .height(NvTopBarHeight)
                .padding(start = if (onBack != null) 8.dp else 16.dp, end = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier.weight(1f),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (onBack != null) {
                    Box(
                        Modifier
                            .size(backSize)
                            .clip(NvShapes.sm)
                            .clickable(role = Role.Button, onClick = onBack)
                            .semantics { contentDescription = backLabel },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(Lucide.ChevronLeft, 18.dp, Nv.text2)
                    }
                }
                leading?.invoke()
                Column(Modifier.weight(1f)) {
                    Text(
                        text = title,
                        style = TextStyle(
                            fontFamily = NomiTheme.families.sans,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 14.sp,
                            lineHeight = 18.sp,
                            color = Nv.text,
                        ),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (subtitle != null) {
                        Text(
                            text = subtitle,
                            style = TextStyle(
                                fontFamily = NomiTheme.families.sans,
                                fontWeight = FontWeight.Normal,
                                fontSize = 11.5.sp,
                                lineHeight = 14.sp,
                                color = Nv.text3,
                            ),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
            if (trailing != null) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    content = trailing,
                )
            }
        }
        if (frosted) {
            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
        }
    }
}

data class NvCommandItem(
    val id: String,
    val group: String,
    val title: String,
    val subtitle: String? = null,
    val crew: Crew? = null,
    val icon: NomiGlyph? = null,
    val onSelect: () -> Unit,
)

@Composable
fun NvCommandPalette(
    open: Boolean,
    query: String,
    onQueryChange: (String) -> Unit,
    items: List<NvCommandItem>,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    emptyText: String = "Nothing matches that search.",
) {
    if (!open) return

    val phone = isPhoneLayout()
    val panelShape = if (phone) RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp) else RoundedCornerShape(16.dp)
    val floatLayers = nvFloatShadows()
    val focusRequester = remember { FocusRequester() }
    val scrimInteraction = remember { MutableInteractionSource() }
    val panelInteraction = remember { MutableInteractionSource() }
    val closeSize = if (phone || NomiTheme.coarsePointer) NvTouchFloor else 30.dp
    val rowMinHeight = if (phone || NomiTheme.coarsePointer) NvTouchFloor else 36.dp

    val grouped = remember(items, query) {
        val needle = query.trim().lowercase()
        val filtered = if (needle.isEmpty()) {
            items
        } else {
            items.filter { item ->
                item.title.lowercase().contains(needle) ||
                    item.group.lowercase().contains(needle) ||
                    (item.subtitle?.lowercase()?.contains(needle) == true) ||
                    (item.crew?.displayName?.lowercase()?.contains(needle) == true)
            }
        }
        filtered.groupBy { it.group }
    }

    LaunchedEffect(open) {
        focusRequester.requestFocus()
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = 0.56f))
                .clickable(
                    interactionSource = scrimInteraction,
                    indication = null,
                    onClick = onDismiss,
                ),
            contentAlignment = if (phone) Alignment.BottomCenter else Alignment.TopCenter,
        ) {
            Column(
                modifier
                    .then(
                        if (phone) {
                            Modifier.fillMaxWidth()
                        } else {
                            Modifier.padding(top = 72.dp, start = 16.dp, end = 16.dp).widthIn(max = 540.dp).fillMaxWidth()
                        },
                    )
                    .nvLayeredShadow(panelShape, floatLayers)
                    .clip(panelShape)
                    .background(Nv.elevated, panelShape)
                    .border(1.dp, Nv.borderStrong, panelShape)
                    .clickable(
                        interactionSource = panelInteraction,
                        indication = null,
                        onClick = {},
                    )
                    .onPreviewKeyEvent { event ->
                        if (event.type == KeyEventType.KeyDown && event.key == Key.Escape) {
                            onDismiss()
                            true
                        } else {
                            false
                        }
                    }
                    .then(if (phone) Modifier.navigationBarsPadding() else Modifier),
            ) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.Search, 16.dp, Nv.text3)
                    val inputStyle = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.Normal,
                        fontSize = if (phone) 16.sp else 14.sp,
                        lineHeight = if (phone) 22.sp else 20.sp,
                        color = Nv.text,
                    )
                    BasicTextField(
                        value = query,
                        onValueChange = onQueryChange,
                        modifier = Modifier
                            .weight(1f)
                            .focusRequester(focusRequester)
                            .testTag("nv-command-input"),
                        singleLine = true,
                        textStyle = inputStyle,
                        cursorBrush = SolidColor(Nv.accent),
                        decorationBox = { innerTextField ->
                            Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterStart) {
                                if (query.isEmpty()) {
                                    Text(
                                        text = "Search commands, crew, or pages",
                                        style = inputStyle.copy(color = Nv.text3),
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                innerTextField()
                            }
                        },
                    )
                    Box(
                        Modifier
                            .size(closeSize)
                            .clip(NvShapes.sm)
                            .clickable(role = Role.Button, onClick = onDismiss)
                            .semantics { contentDescription = "Close search" },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(Lucide.X, 15.dp, Nv.text3)
                    }
                }
                Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                Column(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(max = 380.dp)
                        .verticalScroll(rememberScrollState())
                        .padding(10.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (grouped.isEmpty()) {
                        Box(
                            Modifier.fillMaxWidth().padding(vertical = 18.dp, horizontal = 10.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = emptyText,
                                style = TextStyle(
                                    fontFamily = NomiTheme.families.sans,
                                    fontWeight = FontWeight.Normal,
                                    fontSize = 13.sp,
                                    lineHeight = 18.sp,
                                    color = Nv.text3,
                                ),
                            )
                        }
                    } else {
                        grouped.forEach { (group, groupItems) ->
                            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(
                                    text = group,
                                    style = TextStyle(
                                        fontFamily = NomiTheme.families.sans,
                                        fontWeight = FontWeight.SemiBold,
                                        fontSize = 11.sp,
                                        lineHeight = 14.sp,
                                        color = Nv.text3,
                                    ),
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                                )
                                groupItems.forEach { item ->
                                    NvCommandRow(item, rowMinHeight, onDismiss)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NvCommandRow(
    item: NvCommandItem,
    minHeight: androidx.compose.ui.unit.Dp,
    onDismiss: () -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }

    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = minHeight)
            .dsFocusRing(focused, NvShapes.sm, Nv.accent, 2.dp, offset = (-1).dp)
            .clip(NvShapes.sm)
            .background(if (hovered) Nv.surfaceHover else Color.Transparent, NvShapes.sm)
            .onFocusChanged { focused = it.isFocused }
            .clickable(
                interactionSource = interaction,
                indication = null,
                role = Role.Button,
                onClick = {
                    item.onSelect()
                    onDismiss()
                },
            )
            .padding(horizontal = 10.dp, vertical = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (item.crew != null) {
            Mascot(agent = item.crew, size = 18.dp)
        } else if (item.icon != null) {
            DsIcon(item.icon, 16.dp, Nv.text2)
        }
        Column(Modifier.weight(1f)) {
            Text(
                text = item.title,
                style = TextStyle(
                    fontFamily = NomiTheme.families.sans,
                    fontWeight = FontWeight.Medium,
                    fontSize = 13.sp,
                    lineHeight = 17.sp,
                    color = Nv.text,
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (item.subtitle != null) {
                Text(
                    text = item.subtitle,
                    style = TextStyle(
                        fontFamily = NomiTheme.families.sans,
                        fontWeight = FontWeight.Normal,
                        fontSize = 11.5.sp,
                        lineHeight = 15.sp,
                        color = Nv.text3,
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

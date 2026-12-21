package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.generated.NomiV4Layout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

data class NvSettingsSection(
    val id: String,
    val label: String,
    val icon: NomiGlyph,
)

@Composable
fun NvSettingsShell(
    sections: List<NvSettingsSection>,
    selectedId: String,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
    title: String = "Settings",
    subtitle: String? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        val stacked = maxWidth < 640.dp || isPhoneLayout()
        Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            if (title.isNotEmpty() || !subtitle.isNullOrEmpty()) {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    if (title.isNotEmpty()) {
                        Text(
                            text = title,
                            style = NvType.title.copy(fontWeight = FontWeight.SemiBold),
                            color = Nv.text,
                            modifier = Modifier.semantics { heading() },
                        )
                    }
                    if (!subtitle.isNullOrEmpty()) {
                        Text(
                            text = subtitle,
                            style = NvType.meta,
                            color = Nv.text3,
                        )
                    }
                }
            }

            if (stacked) {
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState())
                            .padding(bottom = 2.dp),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        sections.forEach { sec ->
                            val active = sec.id == selectedId
                            val pillMod = if (active) {
                                Modifier.nvCardSurface(shape = NvShapes.pill, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
                            } else {
                                Modifier
                                    .clip(NvShapes.pill)
                                    .background(Nv.surface.copy(alpha = 0.65f))
                                    .border(1.dp, Nv.border, NvShapes.pill)
                            }
                            Row(
                                modifier = Modifier
                                    .heightIn(min = if (isPhoneLayout() || NomiTheme.coarsePointer) 40.dp else 36.dp)
                                    .then(pillMod)
                                    .semantics { selected = active }
                                    .clickable(role = Role.Tab) { onSelect(sec.id) }
                                    .padding(horizontal = 12.dp, vertical = 6.dp),
                                horizontalArrangement = Arrangement.spacedBy(7.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                DsIcon(sec.icon, 14.dp, if (active) Nv.text else Nv.text2)
                                Text(
                                    text = sec.label,
                                    style = NvType.control.copy(fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium),
                                    color = if (active) Nv.text else Nv.text2,
                                    maxLines = 1,
                                )
                            }
                        }
                    }

                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(14.dp),
                        content = content,
                    )
                }
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(20.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    Column(
                        modifier = Modifier.width(NomiV4Layout.settingsRailW.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        sections.forEach { sec ->
                            val active = sec.id == selectedId
                            val itemShape = RoundedCornerShape(9.dp)
                            val itemMod = if (active) {
                                Modifier.nvCardSurface(shape = itemShape, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
                            } else {
                                Modifier.clip(itemShape)
                            }
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = 34.dp)
                                    .then(itemMod)
                                    .semantics { selected = active }
                                    .clickable(role = Role.Tab) { onSelect(sec.id) }
                                    .padding(horizontal = 10.dp, vertical = 6.dp),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                DsIcon(sec.icon, 14.dp, if (active) Nv.text else Nv.text2)
                                Text(
                                    text = sec.label,
                                    style = NvType.control.copy(fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium),
                                    color = if (active) Nv.text else Nv.text2,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }

                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(14.dp),
                        content = content,
                    )
                }
            }
        }
    }
}

@Composable
fun NvSettingRow(
    title: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    leadingIcon: NomiGlyph? = null,
    onClick: (() -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
) {
    val minH = if (isPhoneLayout() || NomiTheme.coarsePointer || onClick != null) 44.dp else 40.dp
    val clickMod = if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier

    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = minH)
            .then(clickMod)
            .padding(horizontal = 16.dp, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (leadingIcon != null) {
            DsIcon(leadingIcon, 16.dp, Nv.text2)
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = title,
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
            )
            if (!hint.isNullOrEmpty()) {
                Text(
                    text = hint,
                    style = NvType.meta,
                    color = Nv.text3,
                )
            }
        }
        if (trailing != null) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                trailing()
            }
        }
    }
}

@Composable
fun NvPlanCard(
    planName: String,
    progress: Float,
    usageLabel: String,
    modifier: Modifier = Modifier,
    resetLabel: String? = null,
    actionLabel: String = "Manage",
    onClick: (() -> Unit)? = null,
) {
    val shape = RoundedCornerShape(12.dp)
    val clickMod = if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier

    Column(
        modifier = modifier
            .fillMaxWidth()
            .nvCardSurface(shape = shape, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .then(clickMod)
            .padding(horizontal = 13.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(9.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = planName,
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (onClick != null && actionLabel.isNotEmpty()) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = actionLabel,
                        style = NvType.meta,
                        color = Nv.text2,
                    )
                    DsIcon(Lucide.ArrowUpRight, 12.dp, Nv.text2)
                }
            }
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(5.dp)
                .clip(NvShapes.pill)
                .background(Nv.surface2),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(progress.coerceIn(0f, 1f))
                    .fillMaxHeight()
                    .clip(NvShapes.pill)
                    .background(Nv.accent),
            )
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = usageLabel,
                style = NvType.meta.tabular().copy(fontWeight = FontWeight.Medium),
                color = Nv.accentText,
                modifier = Modifier.weight(1f),
            )
            if (!resetLabel.isNullOrEmpty()) {
                Text(
                    text = resetLabel,
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                )
            }
        }
    }
}

@Composable
fun NvInboxRow(
    title: String,
    timeLabel: String,
    checked: Boolean,
    onToggleCheck: () -> Unit,
    modifier: Modifier = Modifier,
    body: String? = null,
    crew: Crew = Crew.Nomi,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
    read: Boolean = false,
) {
    val openText = actionLabel ?: "Open"
    BoxWithConstraints(modifier = modifier.fillMaxWidth().alpha(if (read) 0.55f else 1f)) {
        val compact = maxWidth <= 440.dp
        Column(
            modifier = Modifier.fillMaxWidth().padding(start = 5.dp, end = 16.dp, top = 6.dp, bottom = 6.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clip(NvShapes.sm)
                        .semantics {
                            toggleableState = if (checked) ToggleableState.On else ToggleableState.Off
                            contentDescription = if (checked) "Mark undone" else "Mark done"
                        }
                        .clickable(role = Role.Checkbox, onClick = onToggleCheck),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        modifier = Modifier
                            .size(22.dp)
                            .clip(NvShapes.xs)
                            .background(if (checked) Nv.accent else Nv.bg)
                            .border(
                                width = 1.5.dp,
                                color = if (checked) Nv.accent else Nv.borderStrong,
                                shape = NvShapes.xs,
                            ),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (checked) {
                            DsIcon(Lucide.Check, 12.dp, Nv.accentInk)
                        }
                    }
                }

                Mascot(agent = crew, size = 20.dp, working = false)

                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = title,
                            style = NvType.control.copy(fontWeight = FontWeight.Medium),
                            color = Nv.text,
                            maxLines = if (compact) 2 else 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        if (compact) {
                            Text(
                                text = timeLabel,
                                style = NvType.meta.tabular(),
                                color = Nv.text3,
                            )
                        }
                    }
                    if (!body.isNullOrEmpty()) {
                        Text(
                            text = body,
                            style = NvType.meta,
                            color = Nv.text3,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }

                if (!compact) {
                    Text(
                        text = timeLabel,
                        style = NvType.meta.tabular(),
                        color = Nv.text3,
                    )
                    if (onAction != null) {
                        NvInboxActionPill(label = openText, onClick = onAction)
                    }
                }
            }

            if (compact && onAction != null) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(start = 59.dp, bottom = 4.dp),
                    horizontalArrangement = Arrangement.Start,
                ) {
                    NvInboxActionPill(label = openText, onClick = onAction)
                }
            }
        }
    }
}

@Composable
private fun NvInboxActionPill(label: String, onClick: () -> Unit) {
    val minH = if (NomiTheme.coarsePointer) 36.dp else 30.dp
    Row(
        modifier = Modifier
            .heightIn(min = minH)
            .clip(NvShapes.pill)
            .background(Nv.bg)
            .border(1.dp, Nv.border, NvShapes.pill)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 11.dp, vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = label,
            style = NvType.meta.copy(fontWeight = FontWeight.Medium),
            color = Nv.text,
        )
        DsIcon(Lucide.ArrowRight, 12.dp, Nv.text)
    }
}

package ai.nomi.designsystem.v4

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.MascotStack
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxHeight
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
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

enum class NvStepKind { Think, Read, Edit, Command, Search, Done }

data class NvTimelineStep(
    val id: String,
    val kind: NvStepKind,
    val label: String,
    val detail: String? = null,
    val addedLines: Int? = null,
    val removedLines: Int? = null,
    val chips: List<String> = emptyList(),
    val active: Boolean = false,
)

@Composable
fun NvThinkingTimeline(
    summary: String,
    steps: List<NvTimelineStep>,
    expanded: Boolean,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
    running: Boolean = false,
) {
    val chevronAngle by animateFloatAsState(
        targetValue = if (expanded) 90f else 0f,
        animationSpec = if (NomiTheme.reducedMotion) snap() else tween(durationMillis = NvMotion.baseMs, easing = NvMotion.easeOut),
        label = "nv-thinking-chevron",
    )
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
    val touchMin = if (isPhoneLayout() || NomiTheme.coarsePointer) 44.dp else 28.dp
    val showStepCount = steps.isNotEmpty() && !summary.contains("step", ignoreCase = true)
    val showFinished = !running && steps.isNotEmpty() && steps.last().kind != NvStepKind.Done

    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            modifier = Modifier
                .heightIn(min = touchMin)
                .clip(NvShapes.xs)
                .semantics { stateDescription = if (expanded) "Expanded" else "Collapsed" }
                .clickable(role = Role.Button, onClick = onToggle)
                .padding(start = 0.dp, end = 6.dp, top = 2.dp, bottom = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            NvShimmerText(
                text = summary,
                style = NvType.meta.tabular().copy(fontWeight = FontWeight.Medium),
                active = running,
            )
            if (showStepCount) {
                Text(
                    text = "· ${steps.size} ${if (steps.size == 1) "step" else "steps"}",
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                )
            }
            DsIcon(
                glyph = Lucide.ChevronRight,
                size = 13.dp,
                tint = Nv.text2,
                modifier = Modifier.rotate(chevronAngle),
            )
        }

        AnimatedVisibility(visible = expanded, enter = enterAnim, exit = exitAnim) {
            Column(modifier = Modifier.fillMaxWidth().padding(start = 2.dp, bottom = 2.dp)) {
                steps.forEachIndexed { index, step ->
                    val hasLine = index < steps.lastIndex || showFinished
                    val isStepActive = step.active || (running && index == steps.lastIndex)
                    NvTimelineStepRow(
                        step = step,
                        showLine = hasLine,
                        shimmer = isStepActive,
                        bottomPadding = if (hasLine) 10.dp else 0.dp,
                    )
                }
                if (showFinished) {
                    NvTimelineFinishedRow()
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun NvTimelineStepRow(
    step: NvTimelineStep,
    showLine: Boolean,
    shimmer: Boolean,
    bottomPadding: androidx.compose.ui.unit.Dp,
) {
    Row(
        modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Column(
            modifier = Modifier.width(18.dp).fillMaxHeight(),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            if (step.kind == NvStepKind.Done) {
                Box(
                    modifier = Modifier
                        .padding(top = 2.dp)
                        .size(16.dp)
                        .clip(CircleShape)
                        .background(Nv.accentSoft),
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(Lucide.Check, 11.dp, Nv.accentText)
                }
            } else {
                val glyph = when (step.kind) {
                    NvStepKind.Think -> Lucide.Lightbulb
                    NvStepKind.Read -> Lucide.FileText
                    NvStepKind.Edit -> Lucide.FileCode
                    NvStepKind.Command -> Lucide.Terminal
                    NvStepKind.Search -> Lucide.Globe
                    NvStepKind.Done -> Lucide.Check
                }
                Box(
                    modifier = Modifier.size(width = 18.dp, height = 20.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(glyph, 13.dp, Nv.text3)
                }
            }
            if (showLine) {
                Spacer(modifier = Modifier.height(2.dp))
                Box(
                    modifier = Modifier
                        .width(1.dp)
                        .defaultMinSize(minHeight = 10.dp)
                        .weight(1f)
                        .background(Nv.border),
                )
                Spacer(modifier = Modifier.height(2.dp))
            }
        }

        Column(
            modifier = Modifier.weight(1f).padding(bottom = bottomPadding),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp),
                itemVerticalAlignment = Alignment.CenterVertically,
            ) {
                if (shimmer) {
                    NvShimmerText(
                        text = step.label,
                        style = NvType.meta.copy(fontWeight = FontWeight.Medium, lineHeight = 20.sp),
                        active = true,
                    )
                } else {
                    Text(
                        text = step.label,
                        style = NvType.meta.copy(fontWeight = FontWeight.Medium, lineHeight = 20.sp),
                        color = if (step.kind == NvStepKind.Done) Nv.text else Nv.text2,
                    )
                }
                if (step.addedLines != null) {
                    Text(
                        text = "+${step.addedLines}",
                        style = NvType.monoSm.tabular(),
                        color = Nv.accentText,
                    )
                }
                if (step.removedLines != null) {
                    Text(
                        text = "-${step.removedLines}",
                        style = NvType.monoSm.tabular(),
                        color = Nv.danger,
                    )
                }
            }
            if (!step.detail.isNullOrEmpty()) {
                Text(
                    text = step.detail,
                    style = NvType.meta.copy(lineHeight = 18.sp),
                    color = Nv.text2,
                )
            }
            if (step.chips.isNotEmpty()) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    step.chips.forEach { chip ->
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(7.dp))
                                .background(Nv.surface)
                                .border(1.dp, Nv.border, RoundedCornerShape(7.dp))
                                .padding(horizontal = 9.dp, vertical = 3.dp),
                        ) {
                            Text(
                                text = chip,
                                style = NvType.meta.copy(fontSize = 11.5.sp, fontWeight = FontWeight.Medium),
                                color = Nv.text2,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NvTimelineFinishedRow() {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier.size(width = 18.dp, height = 20.dp),
            contentAlignment = Alignment.Center,
        ) {
            Box(
                modifier = Modifier
                    .size(16.dp)
                    .clip(CircleShape)
                    .background(Nv.accentSoft),
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.Check, 11.dp, Nv.accentText)
            }
        }
        Text(
            text = "Finished",
            style = NvType.meta.copy(fontWeight = FontWeight.Medium, lineHeight = 20.sp),
            color = Nv.text2,
        )
    }
}

data class NvStarterChip(
    val id: String,
    val label: String,
    val crew: Crew,
    val prompt: String = label,
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NvStarterChips(
    chips: List<NvStarterChip>,
    onPick: (NvStarterChip) -> Unit,
    modifier: Modifier = Modifier,
) {
    if (isPhoneLayout()) {
        Row(
            modifier = modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(end = 24.dp),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            chips.forEach { chip -> NvStarterChipItem(chip, onPick) }
        }
    } else {
        FlowRow(
            modifier = modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(7.dp, Alignment.CenterHorizontally),
            verticalArrangement = Arrangement.spacedBy(7.dp),
        ) {
            chips.forEach { chip -> NvStarterChipItem(chip, onPick) }
        }
    }
}

@Composable
private fun NvStarterChipItem(chip: NvStarterChip, onPick: (NvStarterChip) -> Unit) {
    val minH = if (NomiTheme.coarsePointer) 44.dp else 32.dp
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    val fill = if (hovered || pressed) Nv.surfaceHover else Nv.surface.copy(alpha = 0.68f)
    val stroke = if (hovered || pressed) Nv.borderStrong else Nv.border
    Row(
        modifier = Modifier
            .heightIn(min = minH)
            .clip(NvShapes.pill)
            .background(fill)
            .border(1.dp, stroke, NvShapes.pill)
            .clickable(interactionSource = interaction, indication = null, role = Role.Button) { onPick(chip) }
            .padding(horizontal = 11.dp, vertical = 5.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Mascot(agent = chip.crew, size = 16.dp, working = false)
        Text(
            text = chip.label,
            style = NvType.meta.copy(fontWeight = FontWeight.Medium),
            color = Nv.text2,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

data class NvModelOption(
    val key: String,
    val label: String,
    val group: String,
    val subtitle: String? = null,
    val selected: Boolean = false,
)

private val ReasoningLevels = listOf("Low", "Medium", "High")

@Composable
fun NvModelPickerContent(
    options: List<NvModelOption>,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
    reasoning: String? = null,
    onSelectReasoning: ((String) -> Unit)? = null,
    onManageModels: (() -> Unit)? = null,
) {
    val grouped = remember(options) { options.groupBy { it.group } }
    val groupKeys = remember(grouped) { grouped.keys.toList() }
    val manageGroupKey = remember(groupKeys) {
        groupKeys.firstOrNull { it.contains("key", ignoreCase = true) || it.contains("byok", ignoreCase = true) }
            ?: groupKeys.lastOrNull()
    }

    Column(modifier = modifier.fillMaxWidth()) {
        if (options.isEmpty()) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                if (onManageModels != null) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "Models",
                            style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold),
                            color = Nv.text3,
                        )
                        NvManageModelsButton(onManageModels)
                    }
                }
                Text(
                    text = "No models to choose from yet.",
                    style = NvType.meta,
                    color = Nv.text3,
                )
            }
        } else {
            groupKeys.forEachIndexed { index, groupName ->
                if (index > 0) {
                    HorizontalDivider(thickness = 1.dp, color = Nv.border)
                }
                val showManage = onManageModels != null && groupName == manageGroupKey
                val showIncluded = groupName.contains("nomi", ignoreCase = true) && !showManage
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 8.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = groupName,
                            style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.3.sp),
                            color = Nv.text3,
                        )
                        if (showIncluded) {
                            Text(
                                text = "Included",
                                style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.Medium),
                                color = Nv.accentText,
                            )
                        } else if (showManage) {
                            NvManageModelsButton(onManageModels)
                        }
                    }

                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        grouped.getValue(groupName).forEach { option ->
                            NvModelOptionRow(option = option, onClick = { onSelect(option.key) })
                        }
                    }
                }
            }
        }

        if (reasoning != null && onSelectReasoning != null) {
            val activeLevel = ReasoningLevels.firstOrNull { it.equals(reasoning, ignoreCase = true) } ?: "Medium"
            val hint = when (activeLevel) {
                "Low" -> "Quick replies"
                "High" -> "Deep reasoning"
                else -> "Balanced speed"
            }
            HorizontalDivider(thickness = 1.dp, color = Nv.border)
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Nv.rail)
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "Reasoning",
                        style = NvType.meta.copy(fontWeight = FontWeight.SemiBold),
                        color = Nv.text2,
                    )
                    Text(
                        text = hint,
                        style = NvType.meta,
                        color = Nv.text3,
                    )
                }
                NvSegmented(
                    items = ReasoningLevels.map { NvSegment(id = it, label = it) },
                    selectedId = activeLevel,
                    onSelect = onSelectReasoning,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
    }
}

@Composable
private fun NvManageModelsButton(onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .clip(NvShapes.xs)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 4.dp, vertical = 2.dp),
        horizontalArrangement = Arrangement.spacedBy(3.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = "Manage",
            style = NvType.meta.copy(fontSize = 11.sp, fontWeight = FontWeight.Medium),
            color = Nv.text2,
        )
        DsIcon(Lucide.ArrowUpRight, 12.dp, Nv.text2)
    }
}

@Composable
private fun NvModelOptionRow(option: NvModelOption, onClick: () -> Unit) {
    val minH = if (NomiTheme.coarsePointer) 44.dp else 38.dp
    val surfaceModifier = if (option.selected) {
        Modifier.nvCardSurface(shape = NvShapes.md, fill = Nv.surface2, borderColor = Nv.border, showSpecular = true)
    } else {
        Modifier.clip(NvShapes.md)
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = minH)
            .then(surfaceModifier)
            .semantics { selected = option.selected }
            .clickable(role = Role.RadioButton, onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = option.label,
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!option.subtitle.isNullOrEmpty()) {
                Text(
                    text = option.subtitle,
                    style = NvType.meta.copy(fontSize = 11.5.sp),
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Box(modifier = Modifier.size(18.dp), contentAlignment = Alignment.Center) {
            if (option.selected) {
                DsIcon(Lucide.Check, 14.dp, Nv.accentText)
            }
        }
    }
}

@Composable
fun NvCrewRow(
    title: String,
    preview: String,
    crew: List<Crew>,
    timeLabel: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    roleTag: String? = null,
    unreadCount: Int = 0,
    needsYou: Boolean = false,
    working: Boolean = false,
    selected: Boolean = false,
) {
    val lifted = selected || needsYou
    val rowShape = RoundedCornerShape(11.dp)
    val badgeRing = if (lifted) Nv.surface else Nv.rail
    val surfaceModifier = if (lifted) {
        Modifier.nvCardSurface(shape = rowShape, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
    } else {
        Modifier.clip(rowShape)
    }
    val minH = if (isPhoneLayout() || NomiTheme.coarsePointer) 52.dp else 48.dp

    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = minH)
            .then(surfaceModifier)
            .semantics { this.selected = selected }
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier.size(36.dp),
            contentAlignment = Alignment.Center,
        ) {
            if (crew.size >= 2) {
                val members = crew.take(4)
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        members.take(2).forEach { Mascot(agent = it, size = 16.dp, working = false) }
                    }
                    if (members.size > 2) {
                        Row(horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                            members.drop(2).forEach { Mascot(agent = it, size = 16.dp, working = false) }
                        }
                    }
                }
            } else {
                Mascot(agent = crew.firstOrNull() ?: Crew.Nomi, size = 32.dp, working = working)
            }

            if (needsYou) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .offset(x = 2.dp, y = 2.dp)
                        .size(16.dp)
                        .clip(CircleShape)
                        .background(Nv.warnBadgeBg)
                        .border(2.dp, badgeRing, CircleShape)
                        .semantics { contentDescription = "Needs decision" },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = "?",
                        style = NvType.meta.copy(fontSize = 10.sp, fontWeight = FontWeight.Bold, lineHeight = 10.sp),
                        color = Nv.warnBadgeInk,
                    )
                }
            } else if (working) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .size(11.dp)
                        .clip(CircleShape)
                        .background(Nv.accent)
                        .border(2.dp, badgeRing, CircleShape)
                        .semantics { contentDescription = "Working" },
                )
            } else if (unreadCount > 0) {
                val countText = if (unreadCount > 99) "99+" else unreadCount.toString()
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .offset(x = 3.dp, y = 3.dp)
                        .height(18.dp)
                        .widthIn(min = 18.dp)
                        .clip(NvShapes.pill)
                        .background(Nv.accent)
                        .border(1.5.dp, badgeRing, NvShapes.pill)
                        .padding(horizontal = 4.dp)
                        .semantics { contentDescription = "$unreadCount unread" },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = countText,
                        style = NvType.meta.tabular().copy(fontSize = 10.sp, fontWeight = FontWeight.Bold, lineHeight = 10.sp),
                        color = Nv.accentInk,
                    )
                }
            }
        }

        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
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
                    Text(
                        text = title,
                        style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                        color = Nv.text,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    if (!roleTag.isNullOrEmpty()) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(5.dp))
                                .background(Nv.surface2)
                                .padding(horizontal = 6.dp, vertical = 1.dp),
                        ) {
                            Text(
                                text = roleTag,
                                style = NvType.meta.copy(fontSize = 10.sp, fontWeight = FontWeight.Medium),
                                color = Nv.text2,
                                maxLines = 1,
                            )
                        }
                    }
                }
                Text(
                    text = timeLabel,
                    style = NvType.meta.tabular().copy(fontSize = 11.sp),
                    color = Nv.text3,
                    maxLines = 1,
                )
            }
            if (preview.isNotEmpty()) {
                Text(
                    text = preview,
                    style = NvType.meta,
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

enum class NvRunStateKind { Failed, Quota, Stopped, Summary, Pending }

@Composable
fun NvRunStateCard(
    kind: NvRunStateKind,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    primaryLabel: String? = null,
    onPrimary: (() -> Unit)? = null,
    secondaryLabel: String? = null,
    onSecondary: (() -> Unit)? = null,
    crew: List<Crew> = emptyList(),
) {
    if (kind == NvRunStateKind.Summary) {
        Row(
            modifier = modifier.fillMaxWidth().padding(vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(modifier = Modifier.weight(1f).height(1.dp).background(Nv.border))
            Row(
                modifier = Modifier
                    .clip(NvShapes.pill)
                    .background(Nv.surface)
                    .border(1.dp, Nv.border, NvShapes.pill)
                    .padding(horizontal = 12.dp, vertical = 5.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Sparkles, 12.dp, Nv.text3)
                Text(
                    text = title,
                    style = NvType.meta.tabular().copy(fontWeight = FontWeight.Medium),
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Box(modifier = Modifier.weight(1f).height(1.dp).background(Nv.border))
        }
        return
    }

    val cardBorder = when (kind) {
        NvRunStateKind.Failed -> Nv.danger.copy(alpha = 0.36f)
        NvRunStateKind.Quota, NvRunStateKind.Pending -> Nv.warn.copy(alpha = 0.38f)
        NvRunStateKind.Stopped, NvRunStateKind.Summary -> Nv.border
    }
    val iconBg = when (kind) {
        NvRunStateKind.Failed -> Nv.dangerSoft
        NvRunStateKind.Quota, NvRunStateKind.Pending -> Nv.warnSoft
        NvRunStateKind.Stopped, NvRunStateKind.Summary -> Nv.bg
    }
    val iconBorder = when (kind) {
        NvRunStateKind.Failed -> Nv.danger.copy(alpha = 0.30f)
        NvRunStateKind.Quota, NvRunStateKind.Pending -> Nv.warn.copy(alpha = 0.30f)
        NvRunStateKind.Stopped, NvRunStateKind.Summary -> Nv.border
    }
    val iconTint = when (kind) {
        NvRunStateKind.Failed -> Nv.danger
        NvRunStateKind.Quota, NvRunStateKind.Pending -> Nv.warn
        NvRunStateKind.Stopped, NvRunStateKind.Summary -> Nv.text2
    }
    val glyph = when (kind) {
        NvRunStateKind.Failed -> Lucide.TriangleAlert
        NvRunStateKind.Quota -> Lucide.CreditCard
        NvRunStateKind.Pending -> Lucide.WifiOff
        NvRunStateKind.Stopped, NvRunStateKind.Summary -> Lucide.Square
    }
    val primaryIcon = when (kind) {
        NvRunStateKind.Failed -> Lucide.RotateCw
        NvRunStateKind.Pending -> Lucide.Clock
        NvRunStateKind.Stopped -> Lucide.Play
        NvRunStateKind.Quota, NvRunStateKind.Summary -> null
    }
    val mode = if (kind == NvRunStateKind.Failed) LiveRegionMode.Assertive else LiveRegionMode.Polite

    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        val compact = maxWidth <= 440.dp
        val bodyPad = if (compact) 14.dp else 16.dp
        val footPadH = if (compact) 14.dp else 16.dp
        val footPadV = if (compact) 12.dp else 10.dp
        val hasFooter = (primaryLabel != null && onPrimary != null) || (secondaryLabel != null && onSecondary != null)

        Column(
            modifier = Modifier
                .fillMaxWidth()
                .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = cardBorder, showSpecular = true)
                .semantics { liveRegion = mode },
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(bodyPad),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.Top,
            ) {
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(NvShapes.md)
                        .background(iconBg)
                        .border(1.dp, iconBorder, NvShapes.md),
                    contentAlignment = Alignment.Center,
                ) {
                    DsIcon(glyph, 16.dp, iconTint)
                }
                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    if (title.isNotEmpty()) {
                        Text(
                            text = title,
                            style = NvType.title,
                            color = Nv.text,
                        )
                    }
                    if (body.isNotEmpty()) {
                        Text(
                            text = body,
                            style = NvType.body,
                            color = Nv.text2,
                        )
                    }
                    if (crew.isNotEmpty()) {
                        Spacer(modifier = Modifier.height(2.dp))
                        MascotStack(crew = crew, size = 20.dp)
                    }
                }
            }

            if (hasFooter) {
                HorizontalDivider(thickness = 1.dp, color = Nv.border)
                if (compact) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(Nv.rail)
                            .padding(horizontal = footPadH, vertical = footPadV),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (secondaryLabel != null && onSecondary != null) {
                            NvButton(
                                label = secondaryLabel,
                                onClick = onSecondary,
                                modifier = Modifier.weight(1f),
                                variant = NvButtonVariant.Secondary,
                                size = NvButtonSize.Md,
                                fullWidth = true,
                            )
                        }
                        if (primaryLabel != null && onPrimary != null) {
                            NvButton(
                                label = primaryLabel,
                                onClick = onPrimary,
                                modifier = Modifier.weight(1f),
                                variant = NvButtonVariant.Primary,
                                size = NvButtonSize.Md,
                                fullWidth = true,
                                leadingIcon = primaryIcon,
                            )
                        }
                    }
                } else {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(Nv.rail)
                            .padding(horizontal = footPadH, vertical = footPadV),
                        horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (secondaryLabel != null && onSecondary != null) {
                            NvButton(
                                label = secondaryLabel,
                                onClick = onSecondary,
                                variant = NvButtonVariant.Secondary,
                                size = NvButtonSize.Sm,
                            )
                        }
                        if (primaryLabel != null && onPrimary != null) {
                            NvButton(
                                label = primaryLabel,
                                onClick = onPrimary,
                                variant = NvButtonVariant.Primary,
                                size = NvButtonSize.Sm,
                                leadingIcon = primaryIcon,
                            )
                        }
                    }
                }
            }
        }
    }
}

enum class NvStateKind { Empty, Loading, Offline, Error, Cost }

@Composable
fun NvStateBanner(
    kind: NvStateKind,
    title: String,
    modifier: Modifier = Modifier,
    body: String? = null,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
    mascot: Crew = Crew.Nomi,
) {
    when (kind) {
        NvStateKind.Empty -> {
            val dashColor = Nv.borderStrong
            Column(
                modifier = modifier
                    .fillMaxWidth()
                    .clip(NvShapes.lg)
                    .background(Nv.surface)
                    .drawBehind {
                        val strokePx = 1.dp.toPx()
                        val radiusPx = 14.dp.toPx()
                        drawRoundRect(
                            color = dashColor,
                            cornerRadius = CornerRadius(radiusPx, radiusPx),
                            style = Stroke(width = strokePx, pathEffect = PathEffect.dashPathEffect(floatArrayOf(10f, 8f))),
                        )
                    }
                    .padding(horizontal = 20.dp, vertical = 28.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Mascot(agent = mascot, size = 32.dp, working = false)
                Text(
                    text = title,
                    style = NvType.body.copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                    textAlign = TextAlign.Center,
                )
                if (!body.isNullOrEmpty()) {
                    Text(
                        text = body,
                        style = NvType.meta,
                        color = Nv.text2,
                        textAlign = TextAlign.Center,
                    )
                }
                if (actionLabel != null && onAction != null) {
                    Spacer(modifier = Modifier.height(4.dp))
                    NvButton(
                        label = actionLabel,
                        onClick = onAction,
                        variant = NvButtonVariant.Primary,
                        size = NvButtonSize.Sm,
                    )
                }
            }
        }

        NvStateKind.Loading -> {
            Column(
                modifier = modifier
                    .fillMaxWidth()
                    .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
                    .semantics {
                        liveRegion = LiveRegionMode.Polite
                        contentDescription = title
                    }
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                NvSkeleton(modifier = Modifier.fillMaxWidth(0.38f), height = 14.dp)
                NvSkeleton(modifier = Modifier.fillMaxWidth(0.92f), height = 12.dp)
                NvSkeleton(modifier = Modifier.fillMaxWidth(0.76f), height = 12.dp)
            }
        }

        NvStateKind.Offline, NvStateKind.Error, NvStateKind.Cost -> {
            val fill: Color
            val edge: Color
            val iconTint: Color
            val glyph = when (kind) {
                NvStateKind.Offline -> {
                    fill = Nv.warnSoft
                    edge = Nv.warn.copy(alpha = 0.35f)
                    iconTint = Nv.warn
                    Lucide.WifiOff
                }
                NvStateKind.Error -> {
                    fill = Nv.dangerSoft
                    edge = Nv.danger.copy(alpha = 0.35f)
                    iconTint = Nv.danger
                    Lucide.TriangleAlert
                }
                NvStateKind.Cost -> {
                    fill = Nv.accentSoft
                    edge = Nv.accent.copy(alpha = 0.35f)
                    iconTint = Nv.accentText
                    Lucide.Wallet
                }
            }
            val shape = RoundedCornerShape(12.dp)
            val region = if (kind == NvStateKind.Error) LiveRegionMode.Assertive else LiveRegionMode.Polite
            val actionVariant = if (kind == NvStateKind.Cost) NvButtonVariant.Primary else NvButtonVariant.Secondary
            val actionIcon = if (kind == NvStateKind.Error) Lucide.RotateCcw else null

            BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
                val compact = maxWidth <= 440.dp
                if (compact && actionLabel != null && onAction != null) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(shape)
                            .background(fill)
                            .border(1.dp, edge, shape)
                            .semantics { liveRegion = region }
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                            verticalAlignment = Alignment.Top,
                        ) {
                            DsIcon(glyph, 15.dp, iconTint, modifier = Modifier.padding(top = 2.dp))
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(
                                    text = title,
                                    style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                    color = Nv.text,
                                )
                                if (!body.isNullOrEmpty()) {
                                    Text(
                                        text = body,
                                        style = NvType.meta,
                                        color = Nv.text2,
                                    )
                                }
                            }
                        }
                        NvButton(
                            label = actionLabel,
                            onClick = onAction,
                            variant = actionVariant,
                            size = NvButtonSize.Md,
                            fullWidth = true,
                            leadingIcon = actionIcon,
                        )
                    }
                } else {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(shape)
                            .background(fill)
                            .border(1.dp, edge, shape)
                            .semantics { liveRegion = region }
                            .padding(horizontal = 14.dp, vertical = 11.dp),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(glyph, 15.dp, iconTint)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = title,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                            )
                            if (!body.isNullOrEmpty()) {
                                Text(
                                    text = body,
                                    style = NvType.meta,
                                    color = Nv.text2,
                                )
                            }
                        }
                        if (actionLabel != null && onAction != null) {
                            NvButton(
                                label = actionLabel,
                                onClick = onAction,
                                variant = actionVariant,
                                size = NvButtonSize.Sm,
                                leadingIcon = actionIcon,
                            )
                        }
                    }
                }
            }
        }
    }
}

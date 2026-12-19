package ai.nomi.app.screens.memory

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvChoiceChips
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTextarea
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvDotCanvas
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.MemoryItemDto
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.math.abs

private const val CANVAS_DOT_RADIUS_PX = 6f
private const val CANVAS_SELECTED_RING_PX = 14f
private const val CANVAS_TAP_DISTANCE_SQ = 900f

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val SectionSpacing = 18.dp
private val InnerPad = 16.dp
private val SmallSpacing = 8.dp
private val CanvasHeight = 180.dp
private val BottomListPadding = 32.dp

@Composable
private fun kindColor(kind: String): Color = when (kind.lowercase()) {
    "fact" -> Nv.info
    "preference" -> Nv.warn
    "goal" -> Nv.accent
    "habit" -> Nv.violet
    else -> Nv.text3
}

@Composable
fun MemoryScreen(
    viewModel: MemoryViewModel,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    val phone = isPhoneLayout()
    val padH = if (phone) PhonePadH else DesktopPadH
    val safePad = if (phone) Modifier.statusBarsPadding() else Modifier.safeDrawingPadding()

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .then(safePad),
    ) {
        NvTopBar(
            title = "Memory",
            subtitle = "Facts, preferences, goals, and habits Nomi keeps in mind.",
            frosted = true,
        )

        Box(
            Modifier.weight(1f).fillMaxWidth(),
            contentAlignment = Alignment.TopCenter,
        ) {
            if (state.loading && state.memories.isEmpty()) {
                Box(
                    Modifier
                        .widthIn(max = ContentMaxWidth)
                        .fillMaxWidth()
                        .padding(horizontal = padH, vertical = SectionSpacing),
                ) {
                    NvStateBanner(kind = NvStateKind.Loading, title = "Loading memory…")
                }
            } else {
                MemoryContent(
                    state = state,
                    padH = padH,
                    onSelectMemory = viewModel::selectMemory,
                    onQueryChange = viewModel::setQuery,
                    onKindFilter = viewModel::setKindFilter,
                    onEdit = viewModel::openEdit,
                    onConfirm = viewModel::confirmMemory,
                    onDelete = viewModel::deleteMemory,
                )
            }
        }
    }

    val editing = state.editingMemory
    if (state.editOpen && editing != null) {
        EditMemoryDialog(
            memory = editing,
            onDismiss = viewModel::closeEdit,
            onSave = viewModel::saveEdit,
            saving = state.saving,
        )
    }
}

@Composable
private fun MemoryContent(
    state: MemoryUiState,
    padH: androidx.compose.ui.unit.Dp,
    onSelectMemory: (String?) -> Unit,
    onQueryChange: (String) -> Unit,
    onKindFilter: (String?) -> Unit,
    onEdit: (MemoryItemDto) -> Unit,
    onConfirm: (String) -> Unit,
    onDelete: (String) -> Unit,
) {
    Column(
        Modifier
            .widthIn(max = ContentMaxWidth)
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(start = padH, end = padH, top = SectionSpacing, bottom = BottomListPadding),
        verticalArrangement = Arrangement.spacedBy(SectionSpacing),
    ) {
        MemoryStatsRow(state.memories)

        if (state.memories.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                MemorySectionLabel("Memory Map")
                MemoryVectorCanvas(
                    memories = state.memories,
                    selectedId = state.selectedId,
                    onSelectMemory = onSelectMemory,
                )
            }
        }

        MemoryFilterToolbar(
            query = state.query,
            onQueryChange = onQueryChange,
            selectedKind = state.kindFilter,
            onKindFilter = onKindFilter,
        )

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            MemorySectionLabel("Memories (${state.filteredMemories.size})")
            if (state.filteredMemories.isEmpty()) {
                NvStateBanner(
                    kind = NvStateKind.Empty,
                    title = if (state.query.isNotBlank()) "No matching memories" else "No memories stored yet",
                    body = if (state.query.isNotBlank()) {
                        "No memories match \"${state.query}\"."
                    } else {
                        "Facts and preferences from your chats will show up here."
                    },
                    mascot = Crew.Maya,
                )
            } else {
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    state.filteredMemories.forEachIndexed { index, memory ->
                        MemoryItemRow(
                            memory = memory,
                            onEdit = { onEdit(memory) },
                            onConfirm = { onConfirm(memory.id) },
                            onDelete = { onDelete(memory.id) },
                        )
                        if (index < state.filteredMemories.lastIndex) {
                            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun MemorySectionLabel(text: String) {
    Text(
        text = text.uppercase(),
        style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
        color = Nv.text3,
        modifier = Modifier.padding(horizontal = 4.dp).semantics { heading() },
    )
}

@Composable
private fun MemoryStatsRow(memories: List<MemoryItemDto>) {
    val totalCount = memories.size
    val totalRecalled = memories.sumOf { it.uses }
    val needsCheckCount = memories.count { it.needsCheck }

    Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(SmallSpacing),
    ) {
        StatCard(title = "Memories", value = totalCount.toString(), modifier = Modifier.weight(1f))
        StatCard(title = "Recalled", value = totalRecalled.toString(), modifier = Modifier.weight(1f))
        StatCard(
            title = "To Confirm",
            value = needsCheckCount.toString(),
            modifier = Modifier.weight(1f),
            alert = needsCheckCount > 0,
        )
    }
}

@Composable
private fun StatCard(
    title: String,
    value: String,
    modifier: Modifier = Modifier,
    alert: Boolean = false,
) {
    NvCard(modifier = modifier, contentPadding = PaddingValues(14.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = title,
                style = NvType.meta,
                color = Nv.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = value,
                style = NvType.kpi.tabular(),
                color = if (alert) Nv.danger else Nv.text,
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MemoryVectorCanvas(
    memories: List<MemoryItemDto>,
    selectedId: String?,
    onSelectMemory: (String?) -> Unit,
) {
    val infoColor = Nv.info
    val warnColor = Nv.warn
    val accentColor = Nv.accent
    val violetColor = Nv.violet
    val fallbackColor = Nv.text3

    val selectedMemory = remember(selectedId, memories) {
        memories.firstOrNull { it.id == selectedId }
    }

    NvCard(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(InnerPad),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(CanvasHeight)
                    .clip(NvShapes.md)
                    .nvDotCanvas()
                    .border(1.dp, Nv.border, NvShapes.md),
            ) {
                Canvas(
                    Modifier
                        .fillMaxSize()
                        .pointerInput(memories) {
                            detectTapGestures { tapOffset ->
                                val w = size.width.toFloat()
                                val h = size.height.toFloat()
                                val nearest = memories.minByOrNull { m ->
                                    val (px, py) = calculatePoint(m, w, h)
                                    val dx = px - tapOffset.x
                                    val dy = py - tapOffset.y
                                    dx * dx + dy * dy
                                }
                                if (nearest != null) {
                                    val (nx, ny) = calculatePoint(nearest, w, h)
                                    val distSq = (nx - tapOffset.x) * (nx - tapOffset.x) + (ny - tapOffset.y) * (ny - tapOffset.y)
                                    if (distSq <= CANVAS_TAP_DISTANCE_SQ) {
                                        onSelectMemory(nearest.id)
                                    } else {
                                        onSelectMemory(null)
                                    }
                                }
                            }
                        },
                ) {
                    val w = size.width
                    val h = size.height

                    memories.forEach { memory ->
                        val (px, py) = calculatePoint(memory, w, h)
                        val color = when (memory.kind.lowercase()) {
                            "fact" -> infoColor
                            "preference" -> warnColor
                            "goal" -> accentColor
                            "habit" -> violetColor
                            else -> fallbackColor
                        }
                        val isSelected = memory.id == selectedId

                        if (isSelected) {
                            drawCircle(
                                color = color.copy(alpha = 0.35f),
                                radius = CANVAS_SELECTED_RING_PX,
                                center = Offset(px, py),
                            )
                        }

                        drawCircle(
                            color = color,
                            radius = if (isSelected) CANVAS_DOT_RADIUS_PX + 2f else CANVAS_DOT_RADIUS_PX,
                            center = Offset(px, py),
                        )
                    }
                }
            }

            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                listOf("Fact" to infoColor, "Preference" to warnColor, "Goal" to accentColor, "Habit" to violetColor).forEach { (label, dotColor) ->
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(Modifier.size(8.dp).clip(CircleShape).background(dotColor))
                        Text(text = label, style = NvType.meta, color = Nv.text3)
                    }
                }
            }

            if (selectedMemory != null) {
                Text(
                    text = selectedMemory.content,
                    style = NvType.control.copy(fontWeight = FontWeight.Medium),
                    color = Nv.text,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

private fun calculatePoint(memory: MemoryItemDto, width: Float, height: Float): Pair<Float, Float> {
    val padding = 24f
    val innerW = width - (padding * 2f)
    val innerH = height - (padding * 2f)

    return if (memory.embedding.size >= 2) {
        val ex = ((memory.embedding[0] + 1f) / 2f).coerceIn(0f, 1f)
        val ey = ((memory.embedding[1] + 1f) / 2f).coerceIn(0f, 1f)
        (padding + ex * innerW) to (padding + ey * innerH)
    } else {
        val hash = abs(memory.id.hashCode())
        val fx = (hash % 100) / 100f
        val fy = ((hash / 100) % 100) / 100f
        (padding + fx * innerW) to (padding + fy * innerH)
    }
}

@Composable
private fun MemoryFilterToolbar(
    query: String,
    onQueryChange: (String) -> Unit,
    selectedKind: String?,
    onKindFilter: (String?) -> Unit,
) {
    val activeId = selectedKind?.lowercase() ?: "all"
    val items = listOf(
        NvSegment("all", "All"),
        NvSegment("fact", "Fact"),
        NvSegment("preference", "Preference"),
        NvSegment("goal", "Goal"),
        NvSegment("habit", "Habit"),
    )
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        NvInput(
            value = query,
            onValueChange = onQueryChange,
            placeholder = "Search memories...",
            leadingIcon = Lucide.Search,
            modifier = Modifier.fillMaxWidth(),
        )
        NvChoiceChips(
            items = items,
            selectedId = activeId,
            onSelect = { id -> onKindFilter(if (id == "all") null else id) },
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun MemoryItemRow(
    memory: MemoryItemDto,
    onEdit: () -> Unit,
    onConfirm: () -> Unit,
    onDelete: () -> Unit,
) {
    val color = kindColor(memory.kind)
    val iconSize = if (isPhoneLayout()) 40.dp else 34.dp

    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val compact = maxWidth <= 440.dp
        Column(
            Modifier.fillMaxWidth().padding(horizontal = InnerPad, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(Modifier.size(10.dp).clip(CircleShape).background(color))
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = memory.content,
                        style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                        color = Nv.text,
                    )
                    Text(
                        text = "${memory.kind.replaceFirstChar { it.uppercase() }} · used ${memory.uses} times",
                        style = NvType.meta.tabular(),
                        color = Nv.text3,
                    )
                }
                if (!compact) {
                    if (memory.needsCheck) {
                        NvButton(
                            label = "Confirm",
                            onClick = onConfirm,
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Sm,
                        )
                    }
                    MemoryActionIcon(Lucide.Pencil, "Edit memory", Nv.text2, iconSize, onEdit)
                    MemoryActionIcon(Lucide.Trash, "Delete memory", Nv.danger, iconSize, onDelete)
                }
            }
            if (compact) {
                Row(
                    Modifier.fillMaxWidth().padding(start = 20.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (memory.needsCheck) {
                        NvButton(
                            label = "Confirm",
                            onClick = onConfirm,
                            modifier = Modifier.weight(1f),
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Sm,
                            fullWidth = true,
                        )
                    }
                    MemoryActionIcon(Lucide.Pencil, "Edit memory", Nv.text2, iconSize, onEdit)
                    MemoryActionIcon(Lucide.Trash, "Delete memory", Nv.danger, iconSize, onDelete)
                }
            }
        }
    }
}

@Composable
private fun MemoryActionIcon(
    icon: ai.nomi.designsystem.icon.NomiGlyph,
    description: String,
    tint: Color,
    side: androidx.compose.ui.unit.Dp,
    onClick: () -> Unit,
) {
    Box(
        Modifier
            .size(side)
            .clip(NvShapes.sm)
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        DsIcon(icon, 16.dp, tint, contentDescription = description)
    }
}

@Composable
private fun EditMemoryDialog(
    memory: MemoryItemDto,
    onDismiss: () -> Unit,
    onSave: (content: String, kind: String?) -> Unit,
    saving: Boolean,
) {
    var content by remember { mutableStateOf(memory.content) }
    var kind by remember { mutableStateOf(memory.kind) }

    val kindOptions = listOf(
        NvSegment("fact", "Fact"),
        NvSegment("preference", "Preference"),
        NvSegment("goal", "Goal"),
        NvSegment("habit", "Habit"),
    )

    NvModalSurface(
        onDismiss = onDismiss,
        title = "Edit Memory",
    ) {
        NvTextarea(
            value = content,
            onValueChange = { content = it },
            label = "Memory",
            placeholder = "Memory content",
            minLines = 3,
        )
        NvChoiceChips(
            items = kindOptions,
            selectedId = kind.lowercase(),
            onSelect = { kind = it },
            modifier = Modifier.fillMaxWidth(),
        )
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvButton(
                label = "Cancel",
                onClick = onDismiss,
                variant = NvButtonVariant.Ghost,
                size = NvButtonSize.Md,
            )
            NvButton(
                label = if (saving) "Saving…" else "Save",
                onClick = {
                    if (content.isNotBlank()) onSave(content, kind)
                },
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Md,
                enabled = !saving && content.isNotBlank(),
                loading = saving,
            )
        }
    }
}

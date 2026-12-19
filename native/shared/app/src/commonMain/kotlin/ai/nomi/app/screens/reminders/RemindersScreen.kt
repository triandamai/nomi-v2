package ai.nomi.app.screens.reminders

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.Mascot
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
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.ReminderDto
import ai.nomi.network.RemindersResponseDto
import ai.nomi.network.ScheduledTaskDto
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

private const val PAST_ALPHA = 0.55f
private const val DATE_PREFIX_LEN = 16

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val SectionSpacing = 18.dp
private val BottomListPadding = 32.dp

@Composable
fun RemindersScreen(
    viewModel: RemindersViewModel,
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
            title = "Reminders",
            frosted = true,
            trailing = {
                NvButton(
                    label = "New",
                    onClick = viewModel::openCreateSheet,
                    variant = NvButtonVariant.Primary,
                    size = NvButtonSize.Sm,
                    leadingIcon = Lucide.Plus,
                )
            },
        )

        Box(
            Modifier.weight(1f).fillMaxWidth(),
            contentAlignment = Alignment.TopCenter,
        ) {
            val remindersData = state.reminders
            when {
                state.loading && remindersData == null -> Box(
                    Modifier
                        .widthIn(max = ContentMaxWidth)
                        .fillMaxWidth()
                        .padding(horizontal = padH, vertical = SectionSpacing),
                ) {
                    NvStateBanner(kind = NvStateKind.Loading, title = "Loading reminders…")
                }
                remindersData != null -> RemindersContent(
                    data = remindersData,
                    padH = padH,
                    onDone = viewModel::markDone,
                    onCancel = viewModel::cancelReminder,
                    onSnooze10m = viewModel::snooze10m,
                    onSnooze1h = viewModel::snooze1h,
                    onSnoozeTomorrow = viewModel::snoozeTomorrow,
                    onCancelTask = viewModel::cancelScheduledTask,
                )
                state.error != null -> Box(
                    Modifier
                        .widthIn(max = ContentMaxWidth)
                        .fillMaxWidth()
                        .padding(horizontal = padH, vertical = SectionSpacing),
                ) {
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = "Couldn't load reminders",
                        body = state.error ?: "Try again in a moment.",
                    )
                }
            }
        }
    }

    if (state.createSheetOpen) {
        CreateReminderDialog(
            onDismiss = viewModel::closeCreateSheet,
            onConfirm = { title, dueAt, recurrence, notes ->
                viewModel.createReminder(title, dueAt, recurrence, notes)
            },
            saving = state.saving,
        )
    }
}

@Composable
private fun RemindersContent(
    data: RemindersResponseDto,
    padH: androidx.compose.ui.unit.Dp,
    onDone: (String) -> Unit,
    onCancel: (String) -> Unit,
    onSnooze10m: (String) -> Unit,
    onSnooze1h: (String) -> Unit,
    onSnoozeTomorrow: (String) -> Unit,
    onCancelTask: (String) -> Unit,
) {
    Column(
        Modifier
            .widthIn(max = ContentMaxWidth)
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(start = padH, end = padH, top = SectionSpacing, bottom = BottomListPadding),
        verticalArrangement = Arrangement.spacedBy(SectionSpacing),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            RemindersSectionLabel("Upcoming (${data.upcoming.size})")
            if (data.upcoming.isEmpty()) {
                NvStateBanner(
                    kind = NvStateKind.Empty,
                    title = "All clear",
                    body = "No upcoming reminders. Relax!",
                    mascot = Crew.Kala,
                )
            } else {
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    data.upcoming.forEachIndexed { index, reminder ->
                        ReminderItemRow(
                            reminder = reminder,
                            onDone = { onDone(reminder.id) },
                            onCancel = { onCancel(reminder.id) },
                            onSnooze10m = { onSnooze10m(reminder.id) },
                            onSnooze1h = { onSnooze1h(reminder.id) },
                            onSnoozeTomorrow = { onSnoozeTomorrow(reminder.id) },
                        )
                        if (index < data.upcoming.lastIndex) {
                            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                        }
                    }
                }
            }
        }

        if (data.scheduledTasks.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                RemindersSectionLabel("Scheduled Agent Tasks (${data.scheduledTasks.size})")
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    data.scheduledTasks.forEachIndexed { index, task ->
                        ScheduledTaskRow(
                            task = task,
                            onCancel = { onCancelTask(task.id) },
                        )
                        if (index < data.scheduledTasks.lastIndex) {
                            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                        }
                    }
                }
            }
        }

        if (data.past.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                RemindersSectionLabel("Completed (${data.past.size})")
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    data.past.forEachIndexed { index, reminder ->
                        PastReminderRow(reminder)
                        if (index < data.past.lastIndex) {
                            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun RemindersSectionLabel(text: String) {
    Text(
        text = text.uppercase(),
        style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
        color = Nv.text3,
        modifier = Modifier.padding(horizontal = 4.dp).semantics { heading() },
    )
}

@Composable
private fun ReminderItemRow(
    reminder: ReminderDto,
    onDone: () -> Unit,
    onCancel: () -> Unit,
    onSnooze10m: () -> Unit,
    onSnooze1h: () -> Unit,
    onSnoozeTomorrow: () -> Unit,
) {
    var menuExpanded by remember { mutableStateOf(false) }

    val dueText = reminder.dueAt.take(DATE_PREFIX_LEN).replace('T', ' ')
    val subtitle = if (!reminder.notes.isNullOrBlank()) {
        "$dueText · ${reminder.notes}"
    } else {
        dueText
    }

    Row(
        Modifier
            .fillMaxWidth()
            .padding(start = 5.dp, end = 8.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(
            Modifier
                .size(44.dp)
                .clip(NvShapes.sm)
                .semantics {
                    toggleableState = ToggleableState.Off
                    contentDescription = "Mark done"
                }
                .clickable(role = Role.Checkbox, onClick = onDone),
            contentAlignment = Alignment.Center,
        ) {
            Box(
                Modifier
                    .size(22.dp)
                    .clip(NvShapes.xs)
                    .background(Nv.bg)
                    .border(1.5.dp, Nv.borderStrong, NvShapes.xs),
            )
        }
        Mascot(agent = Crew.Kala, size = 20.dp, working = false)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = reminder.title,
                style = NvType.control.copy(fontWeight = FontWeight.Medium),
                color = Nv.text,
            )
            Text(
                text = subtitle,
                style = NvType.meta.tabular(),
                color = Nv.text3,
            )
        }
        Box {
            Box(
                Modifier
                    .size(40.dp)
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button) { menuExpanded = true },
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.Clock, 16.dp, Nv.text2, contentDescription = "Snooze options")
            }
            DropdownMenu(
                expanded = menuExpanded,
                onDismissRequest = { menuExpanded = false },
                shape = NvShapes.md,
                containerColor = Nv.elevated,
                border = BorderStroke(1.dp, Nv.borderStrong),
            ) {
                DropdownMenuItem(
                    text = { Text("+10 minutes", style = NvType.control, color = Nv.text) },
                    onClick = {
                        menuExpanded = false
                        onSnooze10m()
                    },
                )
                DropdownMenuItem(
                    text = { Text("+1 hour", style = NvType.control, color = Nv.text) },
                    onClick = {
                        menuExpanded = false
                        onSnooze1h()
                    },
                )
                DropdownMenuItem(
                    text = { Text("Tomorrow", style = NvType.control, color = Nv.text) },
                    onClick = {
                        menuExpanded = false
                        onSnoozeTomorrow()
                    },
                )
                DropdownMenuItem(
                    text = { Text("Cancel reminder", style = NvType.control, color = Nv.danger) },
                    onClick = {
                        menuExpanded = false
                        onCancel()
                    },
                )
            }
        }
    }
}

@Composable
private fun ScheduledTaskRow(
    task: ScheduledTaskDto,
    onCancel: () -> Unit,
) {
    val runText = task.runAt.take(DATE_PREFIX_LEN).replace('T', ' ')
    val subtitle = "Runs at $runText by ${task.agent}"

    Row(
        Modifier
            .fillMaxWidth()
            .padding(start = 16.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Mascot(agent = Crew.forAgentType(task.agent), size = 22.dp, working = false)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = task.label,
                style = NvType.control.copy(fontWeight = FontWeight.Medium),
                color = Nv.text,
            )
            Text(
                text = subtitle,
                style = NvType.meta.tabular(),
                color = Nv.text3,
            )
        }
        Box(
            Modifier
                .size(40.dp)
                .clip(NvShapes.sm)
                .clickable(role = Role.Button, onClick = onCancel),
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.X, 16.dp, Nv.text2, contentDescription = "Cancel task")
        }
    }
}

@Composable
private fun PastReminderRow(reminder: ReminderDto) {
    val completedDate = reminder.dueAt.take(DATE_PREFIX_LEN).replace('T', ' ')
    Row(
        Modifier
            .fillMaxWidth()
            .alpha(PAST_ALPHA)
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(
            Modifier
                .size(22.dp)
                .clip(NvShapes.xs)
                .background(Nv.accent)
                .border(1.5.dp, Nv.accent, NvShapes.xs),
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.Check, 12.dp, Nv.accentInk)
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = reminder.title,
                style = NvType.control.copy(
                    fontWeight = FontWeight.Medium,
                    textDecoration = TextDecoration.LineThrough,
                ),
                color = Nv.text,
            )
            Text(
                text = "Completed · $completedDate",
                style = NvType.meta.tabular(),
                color = Nv.text3,
            )
        }
    }
}

@Composable
private fun CreateReminderDialog(
    onDismiss: () -> Unit,
    onConfirm: (title: String, dueAt: String, recurrence: String?, notes: String?) -> Unit,
    saving: Boolean,
) {
    var title by remember { mutableStateOf("") }
    var dueAt by remember { mutableStateOf("2026-10-20T09:00:00") }
    var recurrence by remember { mutableStateOf("once") }
    var notes by remember { mutableStateOf("") }

    val recurrenceOptions = listOf(
        NvSegment("once", "Once"),
        NvSegment("daily", "Daily"),
        NvSegment("weekly", "Weekly"),
        NvSegment("monthly", "Monthly"),
    )

    NvModalSurface(
        onDismiss = onDismiss,
        title = "New Reminder",
    ) {
        NvInput(
            value = title,
            onValueChange = { title = it },
            label = "Reminder",
            placeholder = "Remind me to...",
        )
        NvInput(
            value = dueAt,
            onValueChange = { dueAt = it },
            label = "Due Date & Time",
            placeholder = "YYYY-MM-DDTHH:MM:SS",
        )
        NvChoiceChips(
            items = recurrenceOptions,
            selectedId = recurrence,
            onSelect = { recurrence = it },
            modifier = Modifier.fillMaxWidth(),
        )
        NvInput(
            value = notes,
            onValueChange = { notes = it },
            label = "Notes",
            placeholder = "Notes (optional)",
        )
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvButton(label = "Cancel", onClick = onDismiss, variant = NvButtonVariant.Ghost)
            NvButton(
                label = if (saving) "Saving…" else "Save",
                onClick = { if (title.isNotBlank()) onConfirm(title, dueAt, recurrence, notes) },
                variant = NvButtonVariant.Primary,
                enabled = !saving && title.isNotBlank(),
                loading = saving,
            )
        }
    }
}

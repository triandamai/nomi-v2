package ai.nomi.app.screens.projects

import ai.nomi.data.ContainerStat
import ai.nomi.data.DataQueryResult
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.dsFocusRing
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
import ai.nomi.designsystem.v4.NvSegmented
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvSkeleton
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvSwitch
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.feature.chat.formatBytes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private const val FILL = 1f
private const val PERCENT = 100
private const val NO_CHANGE = 0
private const val LOG_LINES_SHOWN = 80
private const val ROWS_SHOWN = 50
private const val CELL_MAX_CHARS = 40
private const val ONE_DECIMAL = 10.0
private const val THOUSAND = 1_000.0
private const val SOURCE_DEV = "development"
private const val SOURCE_PROD = "production"
private const val CONFIRM_DELETE = "delete"
private const val CONFIRM_TRANSFER = "transfer"

private val SectionGap = 14.dp
private val RowGap = 8.dp
private val RowPaddingV = 10.dp
private val StatGap = 8.dp
private val SparkHeight = 64.dp
private val SparkStroke = 2.dp
private val CellWidth = 120.dp
private val CellPadding = 8.dp
private val LogsMaxHeight = 280.dp
private val ResultMaxHeight = 320.dp
private val CodePadding = 12.dp
private val SqlMinHeight = 84.dp
private val BorderWidth = 1.dp

@Composable
internal fun ColumnScope.DomainSheet(
    state: AddressState,
    onEdit: (String) -> Unit,
    onSave: () -> Unit,
    onRetry: () -> Unit,
) {
    val compact = isPhoneLayout()
    when (val loaded = state.address) {
        Loadable.Loading -> SheetLoading("Loading address")
        is Loadable.Failed -> SheetRetry(loaded.message, onRetry)
        is Loadable.Ready -> {
            val address = loaded.value
            val hostname = address.hostname
            ToolTitle("Domain", hostname ?: "Gets an address on its first publish")
            if (hostname == null) {
                NvCard(contentPadding = PaddingValues(14.dp)) {
                    SheetNote("Publish the project first: production gets its address then.")
                }
                return
            }
            if (!address.canEdit) {
                NvCard(contentPadding = PaddingValues(14.dp)) {
                    SheetNote("Only the project's admins can change its address.")
                }
                return
            }
            val check = state.check
            val errorText = when {
                state.error != null -> state.error
                check?.available == false -> check.message ?: "That name is taken"
                else -> null
            }
            val helperText = when {
                state.checking -> "Checking…"
                check?.available == true -> "${check.hostname ?: state.draft} is free"
                check?.available == false -> null
                else -> hostname.substringAfter('.').let { "Your app lives at <name>.$it" }
            }
            NvCard(contentPadding = PaddingValues(16.dp)) {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    NvInput(
                        value = state.draft,
                        onValueChange = onEdit,
                        label = "Name",
                        helper = helperText,
                        error = errorText,
                        leadingIcon = Lucide.Globe,
                    )
                    check?.takeIf { !it.available && it.suggestions.isNotEmpty() }?.suggestions?.let { free ->
                        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Text(
                                text = "Free instead",
                                style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                                color = Nv.text3,
                            )
                            NvChoiceChips(
                                items = free.map { NvSegment(it, it) },
                                selectedId = "",
                                onSelect = onEdit,
                            )
                        }
                    }
                    Row(
                        Modifier.fillMaxWidth().padding(top = 2.dp),
                        horizontalArrangement = Arrangement.End,
                    ) {
                        NvButton(
                            label = if (state.saving) "Saving…" else "Change address",
                            onClick = onSave,
                            variant = NvButtonVariant.Primary,
                            size = NvButtonSize.Md,
                            fullWidth = compact,
                            enabled = !state.saving && state.draft.isNotBlank() && state.draft != address.subdomain && state.check?.available != false,
                            loading = state.saving,
                        )
                    }
                }
            }
        }
    }
}

@Composable
internal fun ColumnScope.MonitorSheet(state: HealthState, onRange: (String) -> Unit, onRetry: () -> Unit) {
    ToolTitle("Monitor", "How production is doing")
    NvSegmented(
        items = TRAFFIC_RANGES.map { NvSegment(it, it) },
        selectedId = state.range,
        onSelect = onRange,
        modifier = Modifier.fillMaxWidth().padding(bottom = SectionGap),
    )
    when (val loaded = state.health) {
        Loadable.Loading -> SheetLoading("Loading production")
        is Loadable.Failed -> SheetRetry(loaded.message, onRetry)
        is Loadable.Ready -> Column(
            Modifier.verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(SectionGap),
        ) {
            val health = loaded.value
            val traffic = health.traffic
            if (traffic == null && health.containers.isEmpty() && health.logLines.isEmpty()) {
                NvStateBanner(
                    kind = NvStateKind.Empty,
                    title = "No production telemetry yet",
                    body = health.logNote ?: "Nothing runs in production yet. Publish to see its traffic here.",
                )
                return@Column
            }
            traffic?.let { t ->
                Row(horizontalArrangement = Arrangement.spacedBy(StatGap)) {
                    Stat("Visitors", t.totals.visitors, t.previous.visitors, Modifier.weight(FILL))
                    Stat("Requests", t.totals.requests, t.previous.requests, Modifier.weight(FILL))
                }
                Row(horizontalArrangement = Arrangement.spacedBy(StatGap)) {
                    Stat("Server errors", t.totals.errors5xx, t.previous.errors5xx, Modifier.weight(FILL))
                    Stat("p95", t.totals.p95Ms, t.previous.p95Ms, Modifier.weight(FILL), suffix = " ms")
                }
                if (t.requestsPerBucket.any { it > 0 }) {
                    NvCard(contentPadding = PaddingValues(12.dp)) {
                        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Text(
                                text = "Requests trend",
                                style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                                color = Nv.text3,
                            )
                            Spark(t.requestsPerBucket)
                        }
                    }
                }
            }
            if (health.containers.isNotEmpty()) {
                Section("Containers") {
                    NvCard(contentPadding = PaddingValues(horizontal = 14.dp, vertical = 4.dp)) {
                        health.containers.forEachIndexed { index, container ->
                            ContainerRow(container)
                            if (index < health.containers.lastIndex) {
                                Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
                            }
                        }
                    }
                }
            }
            Section("Logs") {
                if (health.logLines.isEmpty()) {
                    Text(
                        text = health.logNote ?: "No log lines yet.",
                        style = NvType.meta,
                        color = Nv.text3,
                    )
                } else {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(max = LogsMaxHeight)
                            .clip(NvShapes.md)
                            .background(Nv.bg, NvShapes.md)
                            .border(BorderWidth, Nv.border, NvShapes.md)
                            .verticalScroll(rememberScrollState())
                            .horizontalScroll(rememberScrollState())
                            .padding(CodePadding),
                    ) {
                        Text(
                            text = health.logLines.takeLast(LOG_LINES_SHOWN).joinToString("\n"),
                            style = NvType.monoSm.tabular(),
                            color = Nv.text,
                            softWrap = false,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun Stat(label: String, value: Double?, previous: Double?, modifier: Modifier, suffix: String = "") {
    NvCard(modifier = modifier, contentPadding = PaddingValues(12.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = label,
                style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                color = Nv.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = value?.let { compact(it) + suffix } ?: "—",
                style = NvType.kpi,
                color = Nv.text,
                maxLines = 1,
            )
            change(value, previous)?.let { delta ->
                val toneColor = when {
                    delta.startsWith("+") -> Nv.accentText
                    delta.startsWith("-") -> Nv.danger
                    else -> Nv.text3
                }
                Text(
                    text = delta,
                    style = NvType.meta.tabular(),
                    color = toneColor,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

private fun change(value: Double?, previous: Double?): String? {
    if (value == null || previous == null || previous == 0.0) return null
    val percent = ((value - previous) / previous * PERCENT).toInt()
    return when {
        percent > NO_CHANGE -> "+$percent% vs before"
        percent < NO_CHANGE -> "$percent% vs before"
        else -> "Same as before"
    }
}

private fun compact(value: Double): String =
    if (value >= THOUSAND) "${(value / THOUSAND * ONE_DECIMAL).toInt() / ONE_DECIMAL}k" else value.toInt().toString()

@Composable
private fun Spark(points: List<Double>) {
    val lineColor = Nv.accent
    val fillColor = Nv.accentSoft
    val max = points.maxOrNull()?.takeIf { it > 0 } ?: return
    Canvas(Modifier.fillMaxWidth().height(SparkHeight)) {
        if (points.size < 2) return@Canvas
        val step = size.width / (points.size - 1)
        val stroke = SparkStroke.toPx()
        val areaPath = Path().apply {
            moveTo(0f, size.height)
            points.forEachIndexed { index, value ->
                val y = size.height - (value / max).toFloat() * (size.height - stroke) - stroke / 2f
                lineTo(index * step, y)
            }
            lineTo(size.width, size.height)
            close()
        }
        drawPath(areaPath, color = fillColor)
        points.zipWithNext().forEachIndexed { index, (from, to) ->
            drawLine(
                color = lineColor,
                start = Offset(index * step, size.height - (from / max).toFloat() * (size.height - stroke) - stroke / 2f),
                end = Offset((index + 1) * step, size.height - (to / max).toFloat() * (size.height - stroke) - stroke / 2f),
                strokeWidth = stroke,
                cap = StrokeCap.Round,
            )
        }
    }
}

@Composable
private fun ContainerRow(container: ContainerStat) {
    Row(
        Modifier.fillMaxWidth().padding(vertical = RowPaddingV),
        horizontalArrangement = Arrangement.spacedBy(RowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = container.service,
            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
            color = Nv.text,
            modifier = Modifier.weight(FILL),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        val cpu = container.cpuPercent?.let { "CPU ${(it * ONE_DECIMAL).toInt() / ONE_DECIMAL}%" }
        val memory = container.memoryBytes?.let { used ->
            "RAM ${formatBytes(used)}" + (container.memoryLimitBytes?.let { " / ${formatBytes(it)}" } ?: "")
        }
        Text(
            text = listOfNotNull(cpu, memory).joinToString(" · ").ifEmpty { "Not reporting" },
            style = NvType.monoSm.tabular(),
            color = Nv.text2,
            maxLines = 1,
        )
    }
}

@Composable
internal fun ColumnScope.DatabaseSheet(
    state: DataState,
    relay: Boolean,
    onSource: (production: Boolean) -> Unit,
    onSql: (String) -> Unit,
    onRun: () -> Unit,
    onRetry: () -> Unit,
    onRetrySetup: () -> Unit,
) {
    val compact = isPhoneLayout()
    ToolTitle(if (relay) "Relay" else "Database", if (state.production) "Production data" else "Development data")
    NvSegmented(
        items = listOf(NvSegment(SOURCE_DEV, "Development"), NvSegment(SOURCE_PROD, "Production")),
        selectedId = if (state.production) SOURCE_PROD else SOURCE_DEV,
        onSelect = { onSource(it == SOURCE_PROD) },
        modifier = Modifier.fillMaxWidth().padding(bottom = SectionGap),
    )
    when (val loaded = state.data) {
        Loadable.Loading -> SheetLoading("Loading tables")
        is Loadable.Failed -> SheetRetry(loaded.message, onRetry)
        is Loadable.Ready -> Column(
            Modifier.verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(SectionGap),
        ) {
            val data = loaded.value
            if (data.setupState != null) {
                val kind = when (data.setupState) {
                    "failed" -> NvStateKind.Error
                    "sleeping" -> NvStateKind.Offline
                    else -> NvStateKind.Loading
                }
                val title = when (data.setupState) {
                    "failed" -> "Backend setup failed"
                    "sleeping" -> "Backend is asleep"
                    else -> "Setting up backend"
                }
                val body = when (data.setupState) {
                    "failed" -> data.setupError ?: "Try running setup again."
                    "sleeping" -> "It wakes automatically on the next visit."
                    else -> "Its backend is being prepared."
                }
                NvStateBanner(
                    kind = kind,
                    title = title,
                    body = body,
                    actionLabel = if (data.setupState == "failed") "Try again" else null,
                    onAction = if (data.setupState == "failed") onRetrySetup else null,
                )
                return@Column
            }
            Section("Tables") {
                if (data.tables.isEmpty()) {
                    NvCard(contentPadding = PaddingValues(14.dp)) {
                        Text("No tables yet.", style = NvType.meta, color = Nv.text3)
                    }
                } else {
                    NvCard(contentPadding = PaddingValues(horizontal = 14.dp, vertical = 4.dp)) {
                        data.tables.forEachIndexed { index, table ->
                            Row(
                                Modifier
                                    .fillMaxWidth()
                                    .clip(NvShapes.xs)
                                    .clickable(role = Role.Button, onClickLabel = "Query ${table.name}") {
                                        onSql("select * from ${table.name} limit $ROWS_SHOWN")
                                    }
                                    .padding(vertical = RowPaddingV),
                                horizontalArrangement = Arrangement.spacedBy(RowGap),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                DsIcon(Lucide.Table, 14.dp, Nv.text3)
                                Text(
                                    text = table.name,
                                    style = NvType.mono,
                                    color = Nv.text,
                                    modifier = Modifier.weight(FILL),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = listOfNotNull(table.rows?.let { "~$it rows" }, table.detail).joinToString(" · "),
                                    style = NvType.meta.tabular(),
                                    color = Nv.text3,
                                    maxLines = 1,
                                )
                            }
                            if (index < data.tables.lastIndex) {
                                Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
                            }
                        }
                    }
                }
            }
            Section("Query") {
                SqlEditorBox(
                    value = state.sql,
                    onValueChange = onSql,
                    helper = if (state.production) "Production is read-only here." else null,
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End,
                ) {
                    NvButton(
                        label = if (state.running) "Running…" else "Run",
                        onClick = onRun,
                        variant = NvButtonVariant.Primary,
                        size = NvButtonSize.Md,
                        fullWidth = compact,
                        enabled = state.sql.isNotBlank() && !state.running,
                        loading = state.running,
                        leadingIcon = Lucide.Play,
                    )
                }
                state.queryError?.let { errorMsg ->
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = "Couldn’t run query",
                        body = errorMsg,
                    )
                }
                state.result?.let { ResultTable(it) }
            }
        }
    }
}

@Composable
private fun SqlEditorBox(
    value: String,
    onValueChange: (String) -> Unit,
    helper: String?,
) {
    var focused by remember { mutableStateOf(false) }
    val borderColor = if (focused) Nv.accent else Nv.inputBorder
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(
            text = "SQL",
            style = NvType.meta.copy(fontWeight = FontWeight.Medium),
            color = Nv.text2,
        )
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            modifier = Modifier
                .fillMaxWidth()
                .onFocusChanged { focused = it.isFocused }
                .semantics { contentDescription = "SQL" },
            singleLine = false,
            minLines = 3,
            textStyle = NvType.mono.copy(color = Nv.text),
            cursorBrush = SolidColor(Nv.accent),
            decorationBox = { inner ->
                Box(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = SqlMinHeight)
                        .dsFocusRing(focused, NvShapes.md, Nv.accentSoft, 3.dp, offset = 0.dp)
                        .clip(NvShapes.md)
                        .background(Nv.bg, NvShapes.md)
                        .border(BorderWidth, borderColor, NvShapes.md)
                        .padding(CodePadding),
                    contentAlignment = Alignment.TopStart,
                ) {
                    if (value.isEmpty()) {
                        Text(
                            text = "select * from …",
                            style = NvType.mono.copy(color = Nv.text3),
                        )
                    }
                    inner()
                }
            },
        )
        if (helper != null) {
            Text(text = helper, style = NvType.meta, color = Nv.text3)
        }
    }
}

@Composable
private fun ResultTable(result: DataQueryResult) {
    val summary = buildString {
        if (result.columns.isEmpty()) append("${result.rowsAffected ?: 0} rows changed") else append("${result.rows.size} rows")
        if (result.truncated) append(" (more not shown)")
        append(" · ${result.tookMs.toInt()} ms")
    }
    Column(verticalArrangement = Arrangement.spacedBy(RowGap)) {
        Text(summary, style = NvType.meta.tabular(), color = Nv.text3)
        if (result.columns.isEmpty()) return@Column
        Column(
            Modifier
                .fillMaxWidth()
                .heightIn(max = ResultMaxHeight)
                .clip(NvShapes.md)
                .background(Nv.bg, NvShapes.md)
                .border(BorderWidth, Nv.border, NvShapes.md)
                .verticalScroll(rememberScrollState())
                .horizontalScroll(rememberScrollState()),
        ) {
            Row(Modifier.background(Nv.surface2)) {
                result.columns.forEach { Cell(it, header = true) }
            }
            Box(Modifier.width(CellWidth * result.columns.size).height(BorderWidth).background(Nv.border))
            result.rows.take(ROWS_SHOWN).forEachIndexed { index, row ->
                Row { row.forEach { Cell(it ?: "null", header = false, faint = it == null) } }
                if (index < result.rows.take(ROWS_SHOWN).lastIndex) {
                    Box(Modifier.width(CellWidth * result.columns.size).height(BorderWidth).background(Nv.border))
                }
            }
        }
    }
}

@Composable
private fun Cell(text: String, header: Boolean, faint: Boolean = false) {
    Text(
        text = text.take(CELL_MAX_CHARS),
        style = NvType.monoSm.tabular().copy(fontWeight = if (header) FontWeight.SemiBold else FontWeight.Normal),
        color = when {
            header -> Nv.text
            faint -> Nv.text3
            else -> Nv.text2
        },
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.width(CellWidth).padding(CellPadding),
    )
}

@Composable
internal fun ColumnScope.SettingsSheet(
    state: SettingsState,
    projectName: String,
    canPublish: Boolean,
    onBlurb: (String) -> Unit,
    onShowcase: (Boolean) -> Unit,
    onTakeOffline: () -> Unit,
    onSearch: (String) -> Unit,
    onTransfer: (orgId: String, typedName: String) -> Unit,
    onDelete: (typedName: String) -> Unit,
) {
    val compact = isPhoneLayout()
    var confirming by rememberSaveable { mutableStateOf<String?>(null) }
    var typed by rememberSaveable { mutableStateOf("") }
    var target by rememberSaveable { mutableStateOf<String?>(null) }

    ToolTitle("Settings", projectName)
    Column(
        Modifier.verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(SectionGap),
    ) {
        state.error?.let { errorMsg ->
            NvStateBanner(
                kind = NvStateKind.Error,
                title = "Couldn’t save changes",
                body = errorMsg,
            )
        }
        val showcase = (state.showcase as? Loadable.Ready)?.value
        Section("Showcase") {
            NvCard(contentPadding = PaddingValues(14.dp)) {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "Show this app on the public showcase",
                            style = NvType.body,
                            color = Nv.text,
                            modifier = Modifier.weight(FILL),
                        )
                        NvSwitch(
                            checked = showcase?.showcase == true,
                            onCheckedChange = onShowcase,
                            enabled = showcase?.canEdit == true && !state.busy,
                            contentDescription = "Show this app on the public showcase",
                        )
                    }
                    if (showcase?.canEdit == true) {
                        NvInput(
                            value = state.blurb,
                            onValueChange = onBlurb,
                            label = "Blurb",
                            placeholder = "One line about it",
                        )
                    }
                }
            }
        }
        if (canPublish) {
            Section("Production") {
                NvCard(contentPadding = PaddingValues(14.dp)) {
                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(
                            text = "Take the live app down. Publishing again brings it back.",
                            style = NvType.meta,
                            color = Nv.text2,
                        )
                        NvButton(
                            label = "Take offline",
                            onClick = onTakeOffline,
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Md,
                            fullWidth = compact,
                            enabled = !state.busy,
                            leadingIcon = Lucide.Power,
                        )
                    }
                }
            }
        }
        Section("Move to another organization") {
            NvCard(contentPadding = PaddingValues(14.dp)) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    NvInput(
                        value = state.search,
                        onValueChange = onSearch,
                        label = "Search organizations",
                        placeholder = "Find an organization",
                        leadingIcon = Lucide.Search,
                    )
                    state.targets.forEachIndexed { index, org ->
                        Row(
                            Modifier
                                .fillMaxWidth()
                                .clip(NvShapes.sm)
                                .clickable(role = Role.Button) {
                                    target = org.id
                                    confirming = CONFIRM_TRANSFER
                                    typed = ""
                                }
                                .padding(vertical = RowPaddingV, horizontal = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(RowGap),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = org.name,
                                style = NvType.control.copy(fontWeight = FontWeight.Medium),
                                color = Nv.text,
                                modifier = Modifier.weight(FILL),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = if (org.personal) "Personal" else org.ownerName.orEmpty(),
                                style = NvType.meta,
                                color = Nv.text3,
                                maxLines = 1,
                            )
                            DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3)
                        }
                        if (index < state.targets.lastIndex) {
                            Box(Modifier.fillMaxWidth().height(BorderWidth).background(Nv.border))
                        }
                    }
                }
            }
        }
        Section("Delete") {
            Column(
                Modifier
                    .fillMaxWidth()
                    .nvCardSurface(
                        shape = NvShapes.lg,
                        fill = Nv.surface,
                        borderColor = Nv.danger.copy(alpha = 0.28f),
                        showSpecular = true,
                    )
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    text = "Deletes the project, its files and its publishes for good.",
                    style = NvType.meta,
                    color = Nv.text2,
                )
                NvButton(
                    label = "Delete project",
                    onClick = {
                        confirming = CONFIRM_DELETE
                        typed = ""
                    },
                    variant = NvButtonVariant.Danger,
                    size = NvButtonSize.Md,
                    fullWidth = compact,
                    enabled = !state.busy,
                    leadingIcon = Lucide.Trash,
                )
            }
        }
    }

    confirming?.let { which ->
        val isDelete = which == CONFIRM_DELETE
        NvModalSurface(
            onDismiss = { confirming = null },
            title = if (isDelete) "Type the project's name to delete it" else "Type the project's name to move it",
            subtitle = projectName,
        ) {
            NvInput(
                value = typed,
                onValueChange = { typed = it },
                label = projectName,
                placeholder = projectName,
            )
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(RowGap, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                NvButton(
                    label = "Cancel",
                    onClick = { confirming = null },
                    modifier = if (compact) Modifier.weight(FILL) else Modifier,
                    variant = NvButtonVariant.Ghost,
                    fullWidth = compact,
                )
                NvButton(
                    label = if (isDelete) "Delete" else "Move",
                    onClick = { if (isDelete) onDelete(typed) else target?.let { onTransfer(it, typed) } },
                    modifier = if (compact) Modifier.weight(FILL) else Modifier,
                    variant = if (isDelete) NvButtonVariant.Danger else NvButtonVariant.Primary,
                    fullWidth = compact,
                    enabled = typed.trim() == projectName.trim() && !state.busy,
                    loading = state.busy,
                )
            }
        }
    }
}

@Composable
private fun ToolTitle(title: String, subtitle: String) {
    Column(
        Modifier.fillMaxWidth().padding(bottom = SectionGap),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Text(
            text = title,
            style = NvType.title.copy(fontSize = 18.sp, lineHeight = 22.sp),
            color = Nv.text,
            modifier = Modifier.semantics { heading() },
        )
        Text(
            text = subtitle,
            style = NvType.meta,
            color = Nv.text3,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun Section(title: String, content: @Composable ColumnScope.() -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(RowGap)) {
        Text(
            text = title,
            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
            color = Nv.text2,
        )
        content()
    }
}

@Composable
private fun SheetNote(text: String) {
    Text(
        text = text,
        style = NvType.meta,
        color = Nv.text2,
    )
}

@Composable
private fun SheetLoading(label: String) {
    Column(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = false)
            .semantics { contentDescription = label }
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        NvSkeleton(Modifier.fillMaxWidth(0.4f), height = 14.dp)
        NvSkeleton(Modifier.fillMaxWidth(0.9f), height = 12.dp)
        NvSkeleton(Modifier.fillMaxWidth(0.7f), height = 12.dp)
    }
}

@Composable
private fun SheetRetry(message: String, onRetry: () -> Unit) {
    NvStateBanner(
        kind = NvStateKind.Error,
        title = "Couldn’t load this section",
        body = message,
        actionLabel = "Try again",
        onAction = onRetry,
    )
}

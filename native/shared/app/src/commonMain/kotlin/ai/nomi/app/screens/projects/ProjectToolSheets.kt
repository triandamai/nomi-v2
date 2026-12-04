package ai.nomi.app.screens.projects

import ai.nomi.data.ContainerStat
import ai.nomi.data.DataQueryResult
import ai.nomi.designsystem.component.ButtonGroupOption
import ai.nomi.designsystem.component.NomiButton
import ai.nomi.designsystem.component.NomiButtonGroup
import ai.nomi.designsystem.component.NomiButtonSize
import ai.nomi.designsystem.component.NomiButtonVariant
import ai.nomi.designsystem.component.NomiFilterChip
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.component.NomiSwitch
import ai.nomi.designsystem.component.NomiTextField
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.feature.chat.formatBytes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.action_cancel
import ai.nomi.app.resources.action_saving
import ai.nomi.app.resources.tool_address_later
import ai.nomi.app.resources.tool_admins_only
import ai.nomi.app.resources.tool_backend_asleep
import ai.nomi.app.resources.tool_backend_setup
import ai.nomi.app.resources.tool_blurb
import ai.nomi.app.resources.tool_blurb_hint
import ai.nomi.app.resources.tool_change_address
import ai.nomi.app.resources.tool_checking
import ai.nomi.app.resources.tool_confirm_delete
import ai.nomi.app.resources.tool_confirm_move
import ai.nomi.app.resources.tool_containers
import ai.nomi.app.resources.tool_delete
import ai.nomi.app.resources.tool_delete_body
import ai.nomi.app.resources.tool_delete_project
import ai.nomi.app.resources.tool_dev_data
import ai.nomi.app.resources.tool_development
import ai.nomi.app.resources.tool_free_instead
import ai.nomi.app.resources.tool_lives_at
import ai.nomi.app.resources.tool_loading_address
import ai.nomi.app.resources.tool_loading_production
import ai.nomi.app.resources.tool_loading_tables
import ai.nomi.app.resources.tool_logs
import ai.nomi.app.resources.tool_monitor_sub
import ai.nomi.app.resources.tool_more_hidden
import ai.nomi.app.resources.tool_move
import ai.nomi.app.resources.tool_move_action
import ai.nomi.app.resources.tool_name
import ai.nomi.app.resources.tool_name_free
import ai.nomi.app.resources.tool_name_taken
import ai.nomi.app.resources.tool_no_logs
import ai.nomi.app.resources.tool_no_production
import ai.nomi.app.resources.tool_no_tables
import ai.nomi.app.resources.tool_not_reporting
import ai.nomi.app.resources.tool_offline
import ai.nomi.app.resources.tool_offline_body
import ai.nomi.app.resources.tool_personal
import ai.nomi.app.resources.tool_prod_data
import ai.nomi.app.resources.tool_prod_read_only
import ai.nomi.app.resources.tool_production
import ai.nomi.app.resources.tool_publish_first
import ai.nomi.app.resources.tool_query
import ai.nomi.app.resources.tool_query_table
import ai.nomi.app.resources.tool_requests
import ai.nomi.app.resources.tool_rows
import ai.nomi.app.resources.tool_rows_approx
import ai.nomi.app.resources.tool_rows_changed
import ai.nomi.app.resources.tool_run
import ai.nomi.app.resources.tool_running
import ai.nomi.app.resources.tool_same
import ai.nomi.app.resources.tool_search_orgs
import ai.nomi.app.resources.tool_server_errors
import ai.nomi.app.resources.tool_setup_failed
import ai.nomi.app.resources.tool_setup_failed_why
import ai.nomi.app.resources.tool_showcase
import ai.nomi.app.resources.tool_showcase_toggle
import ai.nomi.app.resources.tool_sql_hint
import ai.nomi.app.resources.tool_tables
import ai.nomi.app.resources.tool_visitors
import ai.nomi.app.resources.tool_vs_before
import ai.nomi.app.resources.try_again
import ai.nomi.app.resources.ws_database
import ai.nomi.app.resources.ws_domain
import ai.nomi.app.resources.ws_monitor
import ai.nomi.app.resources.ws_settings
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.resolve
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

private const val FILL = 1f
private const val TITLE_WEIGHT = 700
private const val PERCENT = 100
private const val NO_CHANGE = 0
private const val LOG_LINES_SHOWN = 80
private const val ROWS_SHOWN = 50
private const val CELL_MAX_CHARS = 40
private const val ONE_DECIMAL = 10.0
private const val THOUSAND = 1_000.0
private const val SOURCE_DEV = "development"
private const val SOURCE_PROD = "production"

private val SectionGap = 16.dp
private val RowGap = 8.dp
private val RowPaddingV = 10.dp
private val StatPadding = 12.dp
private val StatGap = 8.dp
private val SparkHeight = 56.dp
private val SparkStroke = 2.dp
private val CellWidth = 120.dp
private val CellPadding = 8.dp
private val LogsMaxHeight = 280.dp
private val ResultMaxHeight = 320.dp
private val CodePadding = 12.dp

/** `DomainPanel.svelte`: production's address, and moving it to another free name. */
@Composable
internal fun ColumnScope.DomainSheet(
    state: AddressState,
    onEdit: (String) -> Unit,
    onSave: () -> Unit,
    onRetry: () -> Unit,
) {
    when (val loaded = state.address) {
        Loadable.Loading -> SheetLoading(stringResource(Res.string.tool_loading_address))
        is Loadable.Failed -> SheetRetry(loaded.message, onRetry)
        is Loadable.Ready -> {
            val address = loaded.value
            val hostname = address.hostname
            ToolTitle(stringResource(Res.string.ws_domain), hostname ?: stringResource(Res.string.tool_address_later))
            if (hostname == null) {
                SheetNote(stringResource(Res.string.tool_publish_first))
                return
            }
            if (!address.canEdit) {
                SheetNote(stringResource(Res.string.tool_admins_only))
                return
            }
            val check = state.check
            NomiTextField(
                value = state.draft,
                onValueChange = onEdit,
                label = stringResource(Res.string.tool_name),
                supportingText = when {
                    state.checking -> stringResource(Res.string.tool_checking)
                    check?.available == true -> stringResource(Res.string.tool_name_free, check.hostname ?: state.draft)
                    check != null -> check.message ?: stringResource(Res.string.tool_name_taken)
                    else -> stringResource(Res.string.tool_lives_at, hostname.substringAfter('.'))
                },
                isError = state.check?.available == false,
                modifier = Modifier.fillMaxWidth(),
            )
            check?.takeIf { !it.available && it.suggestions.isNotEmpty() }?.suggestions?.let { free ->
                Text(stringResource(Res.string.tool_free_instead), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = RowGap))
                Row(Modifier.horizontalScroll(rememberScrollState()).padding(vertical = RowGap), horizontalArrangement = Arrangement.spacedBy(RowGap)) {
                    free.forEach { name -> NomiFilterChip(label = name, selected = false, onClick = { onEdit(name) }) }
                }
            }
            state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
            Row(Modifier.fillMaxWidth().padding(top = RowGap), horizontalArrangement = Arrangement.End) {
                NomiButton(
                    onClick = onSave,
                    enabled = !state.saving && state.draft.isNotBlank() && state.draft != address.subdomain && state.check?.available != false,
                ) { Text(stringResource(if (state.saving) Res.string.action_saving else Res.string.tool_change_address)) }
            }
        }
    }
}

/** `MonitorPanel.svelte`: production's traffic, its containers and its latest logs. */
@Composable
internal fun ColumnScope.MonitorSheet(state: HealthState, onRange: (String) -> Unit, onRetry: () -> Unit) {
    ToolTitle(stringResource(Res.string.ws_monitor), stringResource(Res.string.tool_monitor_sub))
    NomiButtonGroup(
        options = TRAFFIC_RANGES.map { ButtonGroupOption(it, it) },
        selected = state.range,
        onSelect = onRange,
        modifier = Modifier.fillMaxWidth().padding(bottom = SectionGap),
    )
    when (val loaded = state.health) {
        Loadable.Loading -> SheetLoading(stringResource(Res.string.tool_loading_production))
        is Loadable.Failed -> SheetRetry(loaded.message, onRetry)
        is Loadable.Ready -> Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
            val health = loaded.value
            val traffic = health.traffic
            if (traffic == null && health.containers.isEmpty() && health.logLines.isEmpty()) {
                SheetNote(health.logNote ?: stringResource(Res.string.tool_no_production))
                return@Column
            }
            traffic?.let { t ->
                Row(horizontalArrangement = Arrangement.spacedBy(StatGap)) {
                    Stat(stringResource(Res.string.tool_visitors), t.totals.visitors, t.previous.visitors, Modifier.weight(FILL))
                    Stat(stringResource(Res.string.tool_requests), t.totals.requests, t.previous.requests, Modifier.weight(FILL))
                }
                Row(horizontalArrangement = Arrangement.spacedBy(StatGap)) {
                    Stat(stringResource(Res.string.tool_server_errors), t.totals.errors5xx, t.previous.errors5xx, Modifier.weight(FILL))
                    Stat("p95", t.totals.p95Ms, t.previous.p95Ms, Modifier.weight(FILL), suffix = " ms")
                }
                if (t.requestsPerBucket.any { it > 0 }) Spark(t.requestsPerBucket)
            }
            if (health.containers.isNotEmpty()) {
                Section(stringResource(Res.string.tool_containers)) { health.containers.forEach { ContainerRow(it) } }
            }
            Section(stringResource(Res.string.tool_logs)) {
                if (health.logLines.isEmpty()) {
                    Text(health.logNote ?: stringResource(Res.string.tool_no_logs), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                } else {
                    Text(
                        health.logLines.takeLast(LOG_LINES_SHOWN).joinToString("\n"),
                        style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                        color = MaterialTheme.colorScheme.onSurface,
                        softWrap = false,
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(max = LogsMaxHeight)
                            .clip(MaterialTheme.shapes.medium)
                            .background(MaterialTheme.colorScheme.surfaceContainerLowest)
                            .verticalScroll(rememberScrollState())
                            .horizontalScroll(rememberScrollState())
                            .padding(CodePadding),
                    )
                }
            }
        }
    }
}

@Composable
private fun Stat(label: String, value: Double?, previous: Double?, modifier: Modifier, suffix: String = "") {
    val colors = MaterialTheme.colorScheme
    Column(
        modifier.clip(MaterialTheme.shapes.medium).background(colors.surfaceContainerLowest).padding(StatPadding),
        verticalArrangement = Arrangement.spacedBy(RowGap / 2),
    ) {
        Text(label, style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
        Text(
            value?.let { compact(it) + suffix } ?: "—",
            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight(TITLE_WEIGHT)),
            color = colors.onSurface,
        )
        change(value, previous)?.let { Text(it, style = NomiTheme.metaStyle, color = colors.onSurfaceVariant) }
    }
}

/** "+12% vs before", or null when either period is unknown or empty. */
@Composable
private fun change(value: Double?, previous: Double?): String? {
    if (value == null || previous == null || previous == 0.0) return null
    val percent = ((value - previous) / previous * PERCENT).toInt()
    return when {
        percent > NO_CHANGE -> stringResource(Res.string.tool_vs_before, "+$percent%")
        percent < NO_CHANGE -> stringResource(Res.string.tool_vs_before, "$percent%")
        else -> stringResource(Res.string.tool_same)
    }
}

/** 1234 → "1.2k", 31 → "31". */
private fun compact(value: Double): String =
    if (value >= THOUSAND) "${(value / THOUSAND * ONE_DECIMAL).toInt() / ONE_DECIMAL}k" else value.toInt().toString()

/** Requests per bucket as a single line (`--nomi-chart`'s single-series role is the primary colour here). */
@Composable
private fun Spark(points: List<Double>) {
    val color = MaterialTheme.colorScheme.primary
    val max = points.maxOrNull()?.takeIf { it > 0 } ?: return
    Canvas(Modifier.fillMaxWidth().height(SparkHeight)) {
        if (points.size < 2) return@Canvas
        val step = size.width / (points.size - 1)
        val stroke = SparkStroke.toPx()
        points.zipWithNext().forEachIndexed { index, (from, to) ->
            drawLine(
                color,
                Offset(index * step, size.height - (from / max).toFloat() * size.height),
                Offset((index + 1) * step, size.height - (to / max).toFloat() * size.height),
                strokeWidth = stroke,
                cap = StrokeCap.Round,
            )
        }
    }
}

@Composable
private fun ContainerRow(container: ContainerStat) {
    Row(Modifier.fillMaxWidth().padding(vertical = RowPaddingV / 2), verticalAlignment = Alignment.CenterVertically) {
        Text(container.service, style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold), color = MaterialTheme.colorScheme.onSurface, modifier = Modifier.weight(FILL))
        val cpu = container.cpuPercent?.let { "CPU ${(it * ONE_DECIMAL).toInt() / ONE_DECIMAL}%" }
        val memory = container.memoryBytes?.let { used ->
            "RAM ${formatBytes(used)}" + (container.memoryLimitBytes?.let { " / ${formatBytes(it)}" } ?: "")
        }
        Text(listOfNotNull(cpu, memory).joinToString(" · ").ifEmpty { stringResource(Res.string.tool_not_reporting) }, style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

/** `DatabasePanel.svelte` / `RelayPanel.svelte`: the tables, and a query box with its answer. */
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
    ToolTitle(if (relay) "Relay" else stringResource(Res.string.ws_database), stringResource(if (state.production) Res.string.tool_prod_data else Res.string.tool_dev_data))
    NomiButtonGroup(
        options = listOf(ButtonGroupOption(SOURCE_DEV, stringResource(Res.string.tool_development)), ButtonGroupOption(SOURCE_PROD, stringResource(Res.string.tool_production))),
        selected = if (state.production) SOURCE_PROD else SOURCE_DEV,
        onSelect = { onSource(it == SOURCE_PROD) },
        modifier = Modifier.fillMaxWidth().padding(bottom = SectionGap),
    )
    when (val loaded = state.data) {
        Loadable.Loading -> SheetLoading(stringResource(Res.string.tool_loading_tables))
        is Loadable.Failed -> SheetRetry(loaded.message, onRetry)
        is Loadable.Ready -> Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
            val data = loaded.value
            if (data.setupState != null) {
                SheetNote(
                    when (data.setupState) {
                        "failed" -> data.setupError?.let { stringResource(Res.string.tool_setup_failed_why, it) } ?: stringResource(Res.string.tool_setup_failed)
                        "sleeping" -> stringResource(Res.string.tool_backend_asleep)
                        else -> stringResource(Res.string.tool_backend_setup)
                    },
                )
                if (data.setupState == "failed") NomiButton(onClick = onRetrySetup, variant = NomiButtonVariant.Tonal) { Text(stringResource(Res.string.try_again)) }
                return@Column
            }
            Section(stringResource(Res.string.tool_tables)) {
                if (data.tables.isEmpty()) {
                    Text(stringResource(Res.string.tool_no_tables), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                data.tables.forEach { table ->
                    Row(Modifier.fillMaxWidth().clickable(role = Role.Button, onClickLabel = stringResource(Res.string.tool_query_table, table.name)) { onSql("select * from ${table.name} limit $ROWS_SHOWN") }.padding(vertical = RowPaddingV / 2)) {
                        Text(table.name, style = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace), color = MaterialTheme.colorScheme.onSurface, modifier = Modifier.weight(FILL))
                        Text(
                            listOfNotNull(table.rows?.let { pluralStringResource(Res.plurals.tool_rows_approx, it.toInt(), it) }, table.detail).joinToString(" · "),
                            style = NomiTheme.metaStyle,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }
            Section(stringResource(Res.string.tool_query)) {
                NomiTextField(
                    value = state.sql,
                    onValueChange = onSql,
                    label = "SQL",
                    placeholder = stringResource(Res.string.tool_sql_hint),
                    singleLine = false,
                    supportingText = if (state.production) stringResource(Res.string.tool_prod_read_only) else null,
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(Modifier.fillMaxWidth().padding(top = RowGap), horizontalArrangement = Arrangement.End) {
                    NomiButton(onClick = onRun, enabled = state.sql.isNotBlank() && !state.running) { Text(stringResource(if (state.running) Res.string.tool_running else Res.string.tool_run)) }
                }
                state.queryError?.let { Text(it.resolve(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
                state.result?.let { ResultTable(it) }
            }
        }
    }
}

@Composable
private fun ResultTable(result: DataQueryResult) {
    val colors = MaterialTheme.colorScheme
    val changed = (result.rowsAffected ?: 0).toInt()
    val count = if (result.columns.isEmpty()) {
        pluralStringResource(Res.plurals.tool_rows_changed, changed, changed)
    } else {
        pluralStringResource(Res.plurals.tool_rows, result.rows.size, result.rows.size)
    }
    val moreHidden = stringResource(Res.string.tool_more_hidden)
    val summary = buildString {
        append(count)
        if (result.truncated) append(moreHidden)
        append(" · ${result.tookMs.toInt()} ms")
    }
    Text(summary, style = NomiTheme.metaStyle, color = colors.onSurfaceVariant, modifier = Modifier.padding(vertical = RowGap))
    if (result.columns.isEmpty()) return
    Column(
        Modifier
            .fillMaxWidth()
            .heightIn(max = ResultMaxHeight)
            .clip(MaterialTheme.shapes.medium)
            .background(colors.surfaceContainerLowest)
            .verticalScroll(rememberScrollState())
            .horizontalScroll(rememberScrollState()),
    ) {
        Row(Modifier.background(colors.surfaceContainer)) {
            result.columns.forEach { Cell(it, header = true) }
        }
        result.rows.take(ROWS_SHOWN).forEach { row ->
            Row { row.forEach { Cell(it ?: "null", header = false, faint = it == null) } }
            HorizontalDivider(Modifier.width(CellWidth * result.columns.size), color = colors.outlineVariant)
        }
    }
}

@Composable
private fun Cell(text: String, header: Boolean, faint: Boolean = false) {
    Text(
        text.take(CELL_MAX_CHARS),
        style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace, fontWeight = if (header) FontWeight.Bold else FontWeight.Normal),
        color = if (faint) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.width(CellWidth).padding(CellPadding),
    )
}

/** `SettingsPanel.svelte`: the showcase, taking production offline, moving and deleting the project. */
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
    var confirming by rememberSaveable { mutableStateOf<String?>(null) }
    var typed by rememberSaveable { mutableStateOf("") }
    var target by rememberSaveable { mutableStateOf<String?>(null) }
    ToolTitle(stringResource(Res.string.ws_settings), projectName)
    Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
        val showcase = (state.showcase as? Loadable.Ready)?.value
        Section(stringResource(Res.string.tool_showcase)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(stringResource(Res.string.tool_showcase_toggle), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurface, modifier = Modifier.weight(FILL))
                NomiSwitch(checked = showcase?.showcase == true, onCheckedChange = onShowcase, enabled = showcase?.canEdit == true && !state.busy)
            }
            if (showcase?.canEdit == true) {
                NomiTextField(value = state.blurb, onValueChange = onBlurb, label = stringResource(Res.string.tool_blurb), placeholder = stringResource(Res.string.tool_blurb_hint), modifier = Modifier.fillMaxWidth())
            }
        }
        if (canPublish) {
            Section(stringResource(Res.string.tool_production)) {
                Text(stringResource(Res.string.tool_offline_body), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                NomiButton(onClick = onTakeOffline, variant = NomiButtonVariant.Outlined, enabled = !state.busy) { Text(stringResource(Res.string.tool_offline)) }
            }
        }
        Section(stringResource(Res.string.tool_move)) {
            NomiTextField(value = state.search, onValueChange = onSearch, label = stringResource(Res.string.tool_search_orgs), modifier = Modifier.fillMaxWidth())
            state.targets.forEach { org ->
                Row(
                    Modifier.fillMaxWidth().clip(MaterialTheme.shapes.small).clickable(role = Role.Button) {
                        target = org.id
                        confirming = CONFIRM_TRANSFER
                        typed = ""
                    }.padding(vertical = RowPaddingV / 2),
                ) {
                    Text(org.name, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurface, modifier = Modifier.weight(FILL))
                    Text(if (org.personal) stringResource(Res.string.tool_personal) else org.ownerName.orEmpty(), style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        Section(stringResource(Res.string.tool_delete)) {
            Text(stringResource(Res.string.tool_delete_body), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            NomiButton(
                onClick = {
                    confirming = CONFIRM_DELETE
                    typed = ""
                },
                variant = NomiButtonVariant.Outlined,
                colors = ButtonDefaults.outlinedButtonColors(contentColor = MaterialTheme.colorScheme.error),
                enabled = !state.busy,
            ) { Text(stringResource(Res.string.tool_delete_project)) }
        }
        confirming?.let { which ->
            Section(stringResource(if (which == CONFIRM_DELETE) Res.string.tool_confirm_delete else Res.string.tool_confirm_move)) {
                NomiTextField(value = typed, onValueChange = { typed = it }, label = projectName, modifier = Modifier.fillMaxWidth())
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(RowGap, Alignment.End)) {
                    NomiButton(onClick = { confirming = null }, variant = NomiButtonVariant.Text) { Text(stringResource(Res.string.action_cancel)) }
                    NomiButton(
                        onClick = { if (which == CONFIRM_DELETE) onDelete(typed) else target?.let { onTransfer(it, typed) } },
                        enabled = typed.trim() == projectName.trim() && !state.busy,
                        size = NomiButtonSize.Small,
                    ) { Text(stringResource(if (which == CONFIRM_DELETE) Res.string.tool_delete else Res.string.tool_move_action)) }
                }
            }
        }
    }
}

private const val CONFIRM_DELETE = "delete"
private const val CONFIRM_TRANSFER = "transfer"

@Composable
private fun ToolTitle(title: String, subtitle: String) {
    Column(Modifier.fillMaxWidth().padding(bottom = SectionGap)) {
        Text(title, style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight(TITLE_WEIGHT)), color = MaterialTheme.colorScheme.onSurface)
        Text(subtitle, style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun Section(title: String, content: @Composable ColumnScope.() -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(RowGap)) {
        Text(title, style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold), color = MaterialTheme.colorScheme.onSurface)
        content()
    }
}

@Composable
private fun SheetNote(text: String) {
    Text(text, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(vertical = RowGap))
}

@Composable
private fun SheetLoading(label: String) {
    Box(Modifier.fillMaxWidth().padding(SectionGap), contentAlignment = Alignment.Center) { NomiLoadingIndicator(contentDescription = label) }
}

@Composable
private fun SheetRetry(message: UiText, onRetry: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(RowGap)) {
        Text(message.resolve(), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        NomiButton(onClick = onRetry, variant = NomiButtonVariant.Tonal) { Text(stringResource(Res.string.try_again)) }
    }
}

package ai.nomi.feature.chat.views

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.ds.Mascot

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlinx.datetime.TimeZone
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.step_spoken
import ai.nomi.feature.chat.resources.view_recommended
import org.jetbrains.compose.resources.stringResource

// One composable per display view, on the shared ViewFrame (frontend/src/lib/components/views/*.svelte).

internal const val FILL = 1f
private const val BOLD = 700
private const val SEMIBOLD = 600
private const val BRAND_WEIGHT = 800
internal val TitleWeight = FontWeight(BOLD)
internal val StrongWeight = FontWeight(SEMIBOLD)
internal val GapS = 2.dp
internal val GapXs = 4.dp
internal val GapSm = 6.dp
internal val GapMd = 10.dp
internal val InsetM = 14.dp
internal val GapXl = 16.dp
internal val GapXxl = 24.dp
internal val CellPaddingV = 9.dp
/** Nudges text down to sit level with a dot or mark beside it. */
internal val TextNudge = 3.dp
internal val DotNudge = 5.dp
private val LegendMinWidth = 140.dp
internal val GapM = 8.dp
internal val GapL = 12.dp
internal val FramePadding = 16.dp
internal val Hairline = 1.dp
private const val TITLE_SP = 16f
private const val DETAIL_SP = 14f
private const val SMALL_SP = 13f
private const val ROW_SP = 15f
private const val LINE_HEIGHT = 1.4f

@Composable internal fun detailStyle() = Ds.ui.copy(fontSize = DETAIL_SP.sp, lineHeight = (DETAIL_SP * LINE_HEIGHT).sp)
@Composable internal fun rowStyle() = Ds.body.copy(fontSize = ROW_SP.sp, lineHeight = (ROW_SP * LINE_HEIGHT).sp)
@Composable internal fun smallStyle() = Ds.caption.copy(fontSize = SMALL_SP.sp)

/** `ViewFrame.svelte`: the surface every view sits on — extra-large corner, a hairline, the card colour. */
@Composable
internal fun ViewFrame(title: String?, modifier: Modifier = Modifier, flush: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val shape = DsShapes.lg
    Column(
        modifier
            .fillMaxWidth()
            .clip(shape)
            .background(Ds.surface)
            .border(Hairline, Ds.border, shape)
            .padding(if (flush) 0.dp else FramePadding),
        verticalArrangement = Arrangement.spacedBy(GapL),
    ) {
        title?.let {
            ViewText(
                it,
                style = Ds.body.copy(fontSize = TITLE_SP.sp, fontWeight = TitleWeight),
                color = Ds.text,
                modifier = if (flush) Modifier.padding(start = FramePadding, end = FramePadding, top = InsetM) else Modifier,
            )
        }
        content()
    }
}

/** A list row's separator (`border-top: 1px outline-variant`). */
@Composable
internal fun Rule() = DsRule()

private val MarkSize = 22.dp
private val BulletSize = 6.dp
private val CheckSize = 14.dp
private val ListRowPadding = 10.dp
/** A link's own height on a mouse; a finger gets the touch floor. */
private val LinkMinHeight = 0.dp

@Composable
internal fun ListViewBlock(view: ChatView.List, timeZone: TimeZone) {
    val uri = LocalUriHandler.current
    ViewFrame(view.title) {
        Column {
            view.items.forEachIndexed { i, item ->
                if (i > 0) Rule()
                val done = view.style == ChatView.ListStyle.Check && item.done
                Row(
                    Modifier.fillMaxWidth().padding(top = if (i == 0) 0.dp else ListRowPadding, bottom = if (i == view.items.lastIndex) 0.dp else ListRowPadding),
                    horizontalArrangement = Arrangement.spacedBy(GapL),
                ) {
                    Box(
                        Modifier.padding(top = Hairline).size(MarkSize).clip(CircleShape).then(
                            when {
                                done -> Modifier.background(Ds.accent)
                                view.style == ChatView.ListStyle.Check -> Modifier.border(GapS, Ds.borderStrong, CircleShape)
                                view.style == ChatView.ListStyle.Numbered -> Modifier.background(Ds.surface2)
                                else -> Modifier
                            },
                        ),
                        contentAlignment = Alignment.Center,
                    ) {
                        when {
                            view.style == ChatView.ListStyle.Numbered ->
                                ViewText("${i + 1}", style = Ds.label.copy(fontWeight = TitleWeight), color = Ds.text2)
                            done -> DsIcon(Lucide.Check, CheckSize, Ds.accentInk)
                            view.style == ChatView.ListStyle.Bullet -> Box(Modifier.size(BulletSize).clip(CircleShape).background(Ds.text2))
                        }
                    }
                    Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(GapS)) {
                        val url = item.url
                        ViewText(
                            item.title,
                            style = rowStyle().copy(fontWeight = StrongWeight, textDecoration = if (done) TextDecoration.LineThrough else null),
                            color = when {
                                url != null -> Ds.accent
                                done -> Ds.text2
                                else -> Ds.text
                            },
                            modifier = if (url != null) {
                                Modifier.heightIn(min = touchHeight(LinkMinHeight)).viewFocusRing(DsShapes.xs)
                                    .clickable(role = Role.Button) { uri.openUri(url) }.wrapContentHeight(Alignment.CenterVertically)
                            } else {
                                Modifier
                            },
                        )
                        item.detail?.let { ViewText(it, style = detailStyle(), color = Ds.text2) }
                    }
                    item.meta?.let { ViewText(formatValue(it, item.format, timeZone), style = rowStyle().copy(fontWeight = StrongWeight), color = Ds.text) }
                }
            }
        }
    }
}

/** `TableBlock.svelte`: a table where the bubble is wide, a list (headline, supporting, trailing) where it's narrow. */
private val TableNarrow = 480.dp
private val TableRowMin = 56.dp
private val CellPadding = 10.dp
private val TableMinColumn = 96.dp

@Composable
internal fun TableViewBlock(title: String?, columns: List<ChatView.Column>, rows: List<Map<String, Scalar?>>, timeZone: TimeZone) {
    fun cell(row: Map<String, Scalar?>, column: ChatView.Column) = row[column.key]?.let { formatValue(it, column.format, timeZone) }.orEmpty()
    val body: @Composable () -> Unit = {
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            if (maxWidth < TableNarrow) {
                val parts = tableListColumns(columns, rows)
                val trailing = parts.trailing
                val headline = parts.headline
                val supporting = listOfNotNull(parts.category) + parts.supporting
                Column(Modifier.fillMaxWidth().clip(DsShapes.md).background(Ds.surface2).padding(vertical = GapXs)) {
                    rows.forEachIndexed { i, row ->
                        if (i > 0) Rule()
                        Row(Modifier.fillMaxWidth().heightIn(min = TableRowMin).padding(horizontal = GapL, vertical = GapM), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(GapL)) {
                            Column(Modifier.weight(FILL)) {
                                headline?.let { ViewText(cell(row, it), style = rowStyle(), color = Ds.text, maxLines = 2, overflow = TextOverflow.Ellipsis) }
                                val line = supporting.map { cell(row, it) }.filter { it.isNotEmpty() }.joinToString(" · ")
                                if (line.isNotEmpty()) ViewText(line, style = detailStyle(), color = Ds.text2, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            }
                            trailing?.let { ViewText(cell(row, it), style = detailStyle().copy(fontWeight = StrongWeight), color = Ds.text) }
                        }
                    }
                }
            } else {
                val width = maxOf(TableMinColumn, maxWidth / columns.size.coerceAtLeast(1))
                Column(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState())) {
                    Row {
                        columns.forEach { ViewText(it.label, style = smallStyle().copy(fontWeight = StrongWeight), color = Ds.text2, modifier = Modifier.width(width).padding(CellPadding)) }
                    }
                    rows.forEach { row ->
                        Rule()
                        Row(Modifier.height(IntrinsicSize.Min)) {
                            columns.forEach { column ->
                                val numeric = column.format == ValueFormat.Money || column.format == ValueFormat.Number || column.format == ValueFormat.Percent
                                ViewText(
                                    cell(row, column),
                                    style = rowStyle().copy(fontWeight = if (numeric) StrongWeight else null),
                                    color = Ds.text,
                                    modifier = Modifier.width(width).padding(CellPadding),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
    if (title != null) ViewFrame(title) { body() } else body()
}

private val CompareNarrow = 460.dp
private val CompareLabelWidth = 96.dp
private const val COMPARE_LABEL_SHARE = 0.8f

@Composable
internal fun ComparisonViewBlock(view: ChatView.Comparison, timeZone: TimeZone) {
    fun value(row: ChatView.ComparisonRow, i: Int) = row.values.getOrNull(i)?.let { formatValue(it, null, timeZone) }.orEmpty()
    ViewFrame(view.title) {
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            if (maxWidth < CompareNarrow) {
                Column(verticalArrangement = Arrangement.spacedBy(GapMd)) {
                    view.options.forEachIndexed { i, option ->
                        val best = view.recommended == i
                        Column(
                            Modifier.fillMaxWidth().clip(DsShapes.md).background(Ds.surface2)
                                .then(if (best) Modifier.border(GapS, Ds.accent, DsShapes.md) else Modifier)
                                .padding(horizontal = InsetM, vertical = GapL),
                            verticalArrangement = Arrangement.spacedBy(GapSm),
                        ) {
                            Row(horizontalArrangement = Arrangement.spacedBy(GapM), verticalAlignment = Alignment.CenterVertically) {
                                ViewText(option, style = rowStyle().copy(fontWeight = TitleWeight))
                                if (best) RecommendedBadge()
                            }
                            view.rows.forEach { row ->
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(GapL)) {
                                    ViewText(row.label, style = rowStyle(), color = Ds.text2, modifier = Modifier.weight(FILL))
                                    ViewText(value(row, i), style = rowStyle().copy(fontWeight = StrongWeight), color = Ds.text)
                                }
                            }
                        }
                    }
                }
            } else {
                val labelWidth = maxOf(CompareLabelWidth, maxWidth / (view.options.size + COMPARE_LABEL_SHARE) * COMPARE_LABEL_SHARE)
                Column {
                    Row(Modifier.height(IntrinsicSize.Min)) {
                        Box(Modifier.width(labelWidth))
                        view.options.forEachIndexed { i, option ->
                            val best = view.recommended == i
                            Column(
                                Modifier.weight(FILL).fillMaxHeight()
                                    .then(if (best) Modifier.clip(RoundedCornerShape(topStart = GapL, topEnd = GapL)).background(Ds.surface2) else Modifier)
                                    .padding(horizontal = CellPadding, vertical = CellPaddingV),
                                verticalArrangement = Arrangement.spacedBy(GapXs),
                            ) {
                                ViewText(option, style = rowStyle().copy(fontWeight = TitleWeight), color = Ds.text)
                                if (best) RecommendedBadge()
                            }
                        }
                    }
                    view.rows.forEach { row ->
                        Rule()
                        Row(Modifier.height(IntrinsicSize.Min)) {
                            ViewText(row.label, style = detailStyle(), color = Ds.text2, modifier = Modifier.width(labelWidth).padding(horizontal = CellPadding, vertical = CellPaddingV))
                            view.options.indices.forEach { i ->
                                ViewText(
                                    value(row, i),
                                    style = rowStyle(),
                                    color = Ds.text,
                                    modifier = Modifier.weight(FILL).fillMaxHeight()
                                        .then(if (view.recommended == i) Modifier.background(Ds.surface2) else Modifier)
                                        .padding(horizontal = CellPadding, vertical = CellPaddingV),
                                )
                            }
                        }
                    }
                }
            }
        }
        view.verdict?.let { ViewText(it, style = rowStyle(), color = Ds.text) }
    }
}

@Composable
internal fun RecommendedBadge() {
    ViewText(
        stringResource(Res.string.view_recommended),
        style = Ds.label.copy(fontWeight = StrongWeight),
        color = Ds.accent,
        modifier = Modifier.clip(CircleShape).background(Ds.accentBg).padding(horizontal = GapM, vertical = GapS),
    )
}

private val DotSize = 28.dp
private val StepLine = 2.dp
private val StepGap = 16.dp

@Composable
internal fun StepperViewBlock(view: ChatView.Stepper) {
    ViewFrame(view.title) {
        Column {
            view.steps.forEachIndexed { i, step ->
                val last = i == view.steps.lastIndex
                Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(GapL)) {
                    Column(Modifier.width(DotSize).fillMaxHeight(), horizontalAlignment = Alignment.CenterHorizontally) {
                        val spoken = stringResource(Res.string.step_spoken, step.title, stringResource(step.status.spoken))
                        val (fill, ring, ink) = when (step.status) {
                            ChatView.StepStatus.Done -> Triple(Ds.accent, null, Ds.accentInk)
                            ChatView.StepStatus.Current -> Triple(Ds.accentBg, Ds.accent, Ds.accent)
                            ChatView.StepStatus.Failed -> Triple(Ds.dangerBg, null, Ds.danger)
                            else -> Triple(Color.Transparent, Ds.border, Ds.text2)
                        }
                        Box(
                            Modifier.size(DotSize).clip(CircleShape).background(fill).then(if (ring != null) Modifier.border(GapS, ring, CircleShape) else Modifier),
                            contentAlignment = Alignment.Center,
                        ) {
                            when (step.status) {
                                ChatView.StepStatus.Done -> DsIcon(Lucide.Check, CheckSize, ink)
                                ChatView.StepStatus.Failed -> DsIcon(Lucide.X, CheckSize, ink)
                                else -> ViewText("${i + 1}", style = smallStyle().copy(fontWeight = TitleWeight), color = ink)
                            }
                        }
                        if (!last) {
                            Box(
                                Modifier.padding(vertical = GapS).width(StepLine).weight(FILL).clip(RoundedCornerShape(Hairline))
                                    .background(if (step.status == ChatView.StepStatus.Done) Ds.accent else Ds.border),
                            )
                        }
                    }
                    Column(
                        Modifier.weight(FILL).padding(top = TextNudge, bottom = if (last) 0.dp else StepGap).semantics(mergeDescendants = true) {
                            contentDescription = spoken
                        },
                        verticalArrangement = Arrangement.spacedBy(GapS),
                    ) {
                        val quiet = step.status == ChatView.StepStatus.Upcoming || step.status == ChatView.StepStatus.Skipped
                        ViewText(
                            step.title,
                            style = rowStyle().copy(
                                fontWeight = if (quiet) FontWeight.Medium else StrongWeight,
                                textDecoration = if (step.status == ChatView.StepStatus.Skipped) TextDecoration.LineThrough else null,
                            ),
                            color = if (quiet) Ds.text2 else Ds.text,
                        )
                        step.detail?.let { ViewText(it, style = detailStyle(), color = Ds.text2) }
                    }
                }
            }
        }
    }
}

/** One width for every row's "when" (the web's grid column), so the dots line up. */
private val WhenWidth = 84.dp
private val EventDot = 12.dp
private val EventRing = 3.dp

@Composable
internal fun TimelineViewBlock(view: ChatView.Timeline, timeZone: TimeZone) {
    val whens = view.events.map { formatWhen(it.at, timeZone) }
    ViewFrame(view.title) {
        Column {
            view.events.forEachIndexed { i, event ->
                val w = whens[i]
                // A day is said once: later events that day show only their time.
                val day = if (i > 0 && whens[i - 1].day == w.day && w.time != null) null else w.day
                val last = i == view.events.lastIndex
                Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(GapL)) {
                    Column(Modifier.width(WhenWidth), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(Hairline)) {
                        day?.let { ViewText(it, style = smallStyle().copy(fontWeight = StrongWeight), color = Ds.text2, maxLines = 1) }
                        w.time?.let { ViewText(it, style = rowStyle().copy(fontWeight = StrongWeight), color = Ds.text, maxLines = 1) }
                    }
                    Column(Modifier.width(EventDot).fillMaxHeight(), horizontalAlignment = Alignment.CenterHorizontally) {
                        Box(Modifier.padding(top = DotNudge).size(EventDot).clip(CircleShape).background(Ds.surface).border(EventRing, Ds.accent, CircleShape))
                        if (!last) Box(Modifier.width(StepLine).weight(FILL).background(Ds.border))
                    }
                    Column(Modifier.weight(FILL).padding(bottom = if (last) 0.dp else StepGap), verticalArrangement = Arrangement.spacedBy(GapS)) {
                        ViewText(event.title, style = rowStyle().copy(fontWeight = StrongWeight), color = Ds.text)
                        event.detail?.let { ViewText(it, style = detailStyle(), color = Ds.text2) }
                    }
                }
            }
        }
    }
}

private const val ANSWER_SP = 34f
private const val ANSWER_TRACKING_EM = -0.025f
private const val BRAND_LINE_HEIGHT = 1.1f

@Composable
internal fun toneInk(tone: Tone): Color = when (tone) {
    Tone.Positive -> Ds.accent
    Tone.Negative -> Ds.danger
    Tone.Warning -> Ds.warning
    Tone.Neutral -> Ds.text
}

@Composable
internal fun brandFigure(size: Float) = Ds.display.copy(
    fontSize = size.sp,
    lineHeight = (size * BRAND_LINE_HEIGHT).sp,
    fontWeight = FontWeight(BRAND_WEIGHT),
    letterSpacing = ANSWER_TRACKING_EM.em,
)

/** One result that should stand out: a large value, what it is, a line of context. */
@Composable
internal fun AnswerViewBlock(view: ChatView.Answer, timeZone: TimeZone) {
    ViewFrame(null) {
        Column(verticalArrangement = Arrangement.spacedBy(GapXs)) {
            view.label?.let { ViewText(it, style = detailStyle(), color = Ds.text2) }
            ViewText(formatValue(view.value, view.format, timeZone), style = brandFigure(ANSWER_SP), color = toneInk(view.tone))
            view.detail?.let { ViewText(it, style = rowStyle(), color = Ds.text2) }
        }
    }
}

private val ChartHeight = 200.dp
private val ChartPadTop = 8.dp
private val ChartPadRight = 8.dp
private val ChartPadBottom = 28.dp
private val ChartPadLeft = 52.dp
private val LabelSpacing = 56.dp
private val MaxBar = 28.dp
private val MinBar = 2.dp
private val BarCorner = 4.dp
private const val BAR_GAP_PX = 2f
private const val BAND_SHARE = 0.72f
private const val LINE_WIDTH_DP = 2.5f
private const val POINT_RADIUS_DP = 3.5f
private const val POINTS_HIDE_ABOVE = 20
private const val LABEL_MAX = 10
private const val TICK_SP = 11f
private val DashIntervals = floatArrayOf(2f, 4f)
private val DonutSize = 180.dp
private const val DONUT_RADIUS = 70f
private const val DONUT_STROKE = 26f
private const val DONUT_BOX = 180f
private const val DONUT_GAP = 2f
private const val DONUT_TOTAL_SP = 18f
private const val FULL_CIRCLE = 360f
private const val START_ANGLE = -90f
private const val DONUT_FADE = 0.7f
private const val PERCENT = 100
private const val MIN_PLOT_PX = 60f
private const val DONUT_TOTAL_RISE = 4f
private const val DONUT_CAPTION_DROP = 16f

/** The chart's series colours: the chart colour (primary), then tertiary, secondary, error, outline, inverse primary. */
@Composable
private fun seriesColors(): List<Color> = listOf(Ds.accent, Ds.warning, Ds.text3, Ds.danger, Ds.borderStrong, Ds.heat2)

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ChartViewBlock(view: ChatView.Chart) {
    val palette = seriesColors()
    val measurer = rememberTextMeasurer()
    val tickStyle = TextStyle(fontSize = TICK_SP.sp, color = Ds.text2, fontFamily = Ds.label.fontFamily)
    ViewFrame(view.title) {
        if (view.kind == ChatView.ChartKind.Donut) {
            val values = view.labels.indices.map { i -> (view.series.firstOrNull()?.values?.getOrNull(i) ?: 0.0).coerceAtLeast(0.0) }
            val total = values.sum()
            val n = view.labels.size
            val sliceColors = view.labels.indices.map { i -> lerpColor(Ds.surface, Ds.accent, 1f - (i * DONUT_FADE) / maxOf(1, n - 1)) }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(GapXxl), verticalArrangement = Arrangement.spacedBy(GapXl), itemVerticalAlignment = Alignment.CenterVertically) {
                val totalStyle = TextStyle(fontSize = DONUT_TOTAL_SP.sp, fontWeight = FontWeight(BRAND_WEIGHT), color = Ds.text)
                val track = Ds.surface2
                Canvas(Modifier.size(DonutSize).semantics { contentDescription = view.title ?: view.series.firstOrNull()?.name.orEmpty() }) {
                    val unit = size.minDimension / DONUT_BOX
                    val radius = DONUT_RADIUS * unit
                    val stroke = DONUT_STROKE * unit
                    val topLeft = Offset(center.x - radius, center.y - radius)
                    val arc = Size(radius * 2, radius * 2)
                    drawArc(track, 0f, FULL_CIRCLE, false, topLeft, arc, style = Stroke(stroke))
                    var start = START_ANGLE
                    values.forEachIndexed { i, v ->
                        val sweep = if (total > 0) (v / total).toFloat() * FULL_CIRCLE else 0f
                        if (sweep > 0f) drawArc(sliceColors[i], start, (sweep - DONUT_GAP).coerceAtLeast(0f), false, topLeft, arc, style = Stroke(stroke))
                        start += sweep
                    }
                    centeredText(measurer, formatTick(total, view.format), totalStyle, Offset(center.x, center.y - DONUT_TOTAL_RISE * unit))
                    centeredText(measurer, view.series.firstOrNull()?.name.orEmpty(), tickStyle, Offset(center.x, center.y + DONUT_CAPTION_DROP * unit))
                }
                Column(Modifier.widthIn(min = LegendMinWidth), verticalArrangement = Arrangement.spacedBy(GapSm)) {
                    view.labels.forEachIndexed { i, label ->
                        LegendRow(sliceColors[i], label, if (total > 0) "${(values[i] / total * PERCENT).toInt()}%" else "0%")
                    }
                }
            }
        } else {
            val all = view.series.flatMap { it.values }
            val low = minOf(0.0, all.minOrNull() ?: 0.0)
            val ticks = chartScale((all.maxOrNull() ?: 0.0).coerceAtLeast(0.0) - low).map { it + low }
            val top = ticks.lastOrNull() ?: 1.0
            val grid = Ds.border
            Canvas(Modifier.fillMaxWidth().height(ChartHeight).semantics { contentDescription = view.title ?: view.series.joinToString(", ") { it.name } }) {
                val left = ChartPadLeft.toPx()
                val plotW = (size.width - left - ChartPadRight.toPx()).coerceAtLeast(MIN_PLOT_PX)
                val plotH = size.height - ChartPadTop.toPx() - ChartPadBottom.toPx()
                fun y(v: Double) = (ChartPadTop.toPx() + plotH - ((v - low) / (top - low).let { if (it == 0.0) 1.0 else it }) * plotH).toFloat()
                val band = plotW / view.labels.size.coerceAtLeast(1)
                fun x(i: Int) = left + band * i + band / 2
                ticks.forEach { t ->
                    drawLine(grid, Offset(left, y(t)), Offset(left + plotW, y(t)), Hairline.toPx(), pathEffect = if (t == 0.0) null else PathEffect.dashPathEffect(DashIntervals.map { it * density }.toFloatArray()))
                    val label = measurer.measure(AnnotatedString(formatTick(t, view.format)), tickStyle)
                    drawText(label, topLeft = Offset(left - GapM.toPx() - label.size.width, y(t) - label.size.height / 2))
                }
                val every = maxOf(1, kotlin.math.ceil(view.labels.size / maxOf(1f, (plotW / LabelSpacing.toPx()).toInt().toFloat())).toInt())
                view.labels.forEachIndexed { i, raw ->
                    if (i % every == 0) {
                        val text = if (raw.length > LABEL_MAX) raw.take(LABEL_MAX - 1) + "…" else raw
                        val label = measurer.measure(AnnotatedString(text), tickStyle)
                        drawText(label, topLeft = Offset(x(i) - label.size.width / 2, size.height - GapM.toPx() - label.size.height))
                    }
                }
                if (view.kind == ChatView.ChartKind.Bar) {
                    val barW = ((band * BAND_SHARE) / view.series.size.coerceAtLeast(1)).coerceIn(MinBar.toPx(), MaxBar.toPx())
                    view.series.forEachIndexed { s, series ->
                        series.values.forEachIndexed { i, v ->
                            val bx = x(i) - barW * view.series.size / 2 + s * barW
                            val yTop = minOf(y(v), y(0.0))
                            val h = maxOf(1f, kotlin.math.abs(y(0.0) - y(v)))
                            val r = minOf(BarCorner.toPx(), (barW - BAR_GAP_PX) / 2)
                            drawRoundRect(palette[s % palette.size], Offset(bx + BAR_GAP_PX / 2, yTop), Size(barW - BAR_GAP_PX, h), CornerRadius(r, r))
                        }
                    }
                } else {
                    view.series.forEachIndexed { s, series ->
                        val color = palette[s % palette.size]
                        val path = Path()
                        series.values.forEachIndexed { i, v -> if (i == 0) path.moveTo(x(i), y(v)) else path.lineTo(x(i), y(v)) }
                        drawPath(path, color, style = Stroke(LINE_WIDTH_DP * density, cap = StrokeCap.Round, join = StrokeJoin.Round))
                        if (view.labels.size <= POINTS_HIDE_ABOVE) series.values.forEachIndexed { i, v -> drawCircle(color, POINT_RADIUS_DP * density, Offset(x(i), y(v))) }
                    }
                }
            }
            if (view.series.size > 1) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(GapXl), verticalArrangement = Arrangement.spacedBy(GapSm)) {
                    view.series.forEachIndexed { s, series -> LegendRow(palette[s % palette.size], series.name, null) }
                }
            }
        }
    }
}

private val Swatch = 10.dp

@Composable
private fun LegendRow(color: Color, name: String, value: String?) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(GapM)) {
        Box(Modifier.size(Swatch).clip(RoundedCornerShape(TextNudge)).background(color))
        ViewText(name, style = smallStyle(), color = Ds.text2)
        value?.let { ViewText(it, style = smallStyle().copy(fontWeight = StrongWeight), color = Ds.text) }
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.centeredText(measurer: TextMeasurer, text: String, style: TextStyle, at: Offset) {
    val layout = measurer.measure(AnnotatedString(text), style)
    drawText(layout, topLeft = Offset(at.x - layout.size.width / 2, at.y - layout.size.height / 2))
}

/** `color-mix(in srgb, to share%, from)`. */
private fun lerpColor(from: Color, to: Color, share: Float) = Color(
    red = from.red + (to.red - from.red) * share,
    green = from.green + (to.green - from.green) * share,
    blue = from.blue + (to.blue - from.blue) * share,
    alpha = 1f,
)

private val LinkTextPaddingH = 16.dp
private val LinkTextPaddingV = 14.dp

private val TaskAvatar = 32.dp

/** Work going on in the background: what it is, who has it, where it stands, how far along. */
@Composable
internal fun TaskViewBlock(view: ChatView.Task, agent: String?) {
    val who = view.agent ?: agent
    ViewFrame(null) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(GapL)) {
            Mascot(crewFor(who), TaskAvatar, working = view.status == ChatView.TaskStatus.Running)
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(GapS)) {
                ViewText(view.title, style = rowStyle().copy(fontWeight = TitleWeight), color = Ds.text)
                view.detail?.let { ViewText(it, style = detailStyle(), color = Ds.text2) }
            }
            val (bg, ink) = when (view.status) {
                ChatView.TaskStatus.Running -> Ds.accentBg to Ds.accent
                ChatView.TaskStatus.Done -> Ds.surface2 to Ds.text
                ChatView.TaskStatus.Failed -> Ds.dangerBg to Ds.danger
                ChatView.TaskStatus.Queued -> Ds.surface2 to Ds.text2
            }
            ViewText(stringResource(view.status.label), style = smallStyle().copy(fontWeight = StrongWeight), color = ink, modifier = Modifier.clip(CircleShape).background(bg).padding(horizontal = GapMd, vertical = GapXs))
        }
        val progress = view.progress
        if (progress != null && view.status != ChatView.TaskStatus.Failed) {
            val shown = if (view.status == ChatView.TaskStatus.Done) 1f else progress.toFloat().coerceIn(0f, 1f)
            TaskTrack(shown, view.title)
        }
    }
}

private val ShellMaxHeight = 320.dp
private const val COPIED_RESET_MS = 1500L
private const val SHELL_SP = 13f
private const val SHELL_LINE_HEIGHT = 1.5f
private const val SHELL_BAR_SP = 12f
private const val BAR_INK_ALPHA = 0.14f
private const val CWD_ALPHA = 0.7f
private val ShellCopySize = 44.dp


private val TrackHeight = 4.dp

/** How far a task is along: the accent over a surface-2 track, fully rounded. */
@Composable
private fun TaskTrack(share: Float, label: String) {
    Box(
        Modifier.fillMaxWidth().height(TrackHeight).clip(DsShapes.full).background(Ds.surface2)
            .semantics { contentDescription = label; progressBarRangeInfo = ProgressBarRangeInfo(share, 0f..1f) },
    ) {
        Box(Modifier.fillMaxWidth(share).height(TrackHeight).clip(DsShapes.full).background(Ds.accent))
    }
}

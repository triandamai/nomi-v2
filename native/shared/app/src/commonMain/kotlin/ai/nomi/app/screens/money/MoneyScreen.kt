package ai.nomi.app.screens.money

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvSegmented
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.BudgetDto
import ai.nomi.network.CategoryTotalDto
import ai.nomi.network.DayTotalDto
import ai.nomi.network.MoneySummaryDto
import ai.nomi.network.TransactionDto
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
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
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.math.abs

private const val ZERO_CENTS = 0L
private const val CENTS_DIVISOR = 100.0
private const val CENTS_MULTIPLIER = 100L
private const val BAR_SPACING_RATIO = 0.25f
private const val BAR_CORNER_RADIUS_PX = 6f
private const val PERCENT_MULTIPLIER = 100

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val SectionSpacing = 18.dp
private val InnerCardPadding = 16.dp
private val ChartHeight = 140.dp
private val BottomListPadding = 32.dp

private fun formatCents(cents: Long): String {
    val dollars = cents.toDouble() / CENTS_DIVISOR
    val isNegative = cents < ZERO_CENTS
    val absVal = abs(dollars)
    val integerPart = absVal.toLong()
    val fractionPart = ((absVal - integerPart) * CENTS_MULTIPLIER).toLong()
    val formattedFraction = fractionPart.toString().padStart(2, '0')
    val prefix = if (isNegative) "-$" else "$"
    return "$prefix$integerPart.$formattedFraction"
}

@Composable
fun MoneyScreen(
    viewModel: MoneyViewModel,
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
            title = "Money",
            frosted = true,
            trailing = {
                NvButton(
                    label = "Add",
                    onClick = viewModel::openAddTransaction,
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
            val summary = state.summary
            when {
                state.loading && summary == null -> Box(
                    Modifier
                        .widthIn(max = ContentMaxWidth)
                        .fillMaxWidth()
                        .padding(horizontal = padH, vertical = SectionSpacing),
                ) {
                    NvStateBanner(kind = NvStateKind.Loading, title = "Loading money data…")
                }
                summary != null -> MoneyContent(
                    summary = summary,
                    padH = padH,
                    onPreviousMonth = viewModel::onPreviousMonth,
                    onNextMonth = viewModel::onNextMonth,
                    onOpenBudget = viewModel::openSetBudget,
                )
                state.error != null -> Box(
                    Modifier
                        .widthIn(max = ContentMaxWidth)
                        .fillMaxWidth()
                        .padding(horizontal = padH, vertical = SectionSpacing),
                ) {
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = "Couldn't load spending",
                        body = state.error ?: "Try again in a moment.",
                    )
                }
            }
        }
    }

    if (state.addTransactionOpen) {
        AddTransactionDialog(
            onDismiss = viewModel::closeAddTransaction,
            onConfirm = { desc, amount, cat, kind, date ->
                viewModel.createTransaction(desc, amount, cat, kind, date)
            },
            saving = state.saving,
        )
    }

    if (state.setBudgetOpen) {
        SetBudgetDialog(
            categories = state.summary?.byCategory?.map { it.category } ?: emptyList(),
            onDismiss = viewModel::closeSetBudget,
            onConfirm = { cat, limit ->
                viewModel.setBudget(cat, limit)
            },
            saving = state.saving,
        )
    }
}

@Composable
private fun MoneyContent(
    summary: MoneySummaryDto,
    padH: androidx.compose.ui.unit.Dp,
    onPreviousMonth: () -> Unit,
    onNextMonth: () -> Unit,
    onOpenBudget: () -> Unit,
) {
    Column(
        Modifier
            .widthIn(max = ContentMaxWidth)
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(start = padH, end = padH, top = SectionSpacing, bottom = BottomListPadding),
        verticalArrangement = Arrangement.spacedBy(SectionSpacing),
    ) {
        MonthHeader(
            month = summary.month,
            onPrevious = onPreviousMonth,
            onNext = onNextMonth,
        )

        SpendingHeroCard(summary)

        if (summary.byDay.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                MoneySectionLabel("Daily Spending")
                DailySpendingChart(summary.byDay)
            }
        }

        if (summary.byCategory.isNotEmpty() || summary.budgets.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    MoneySectionLabel("Categories & Budgets")
                    NvButton(
                        label = "Budget",
                        onClick = onOpenBudget,
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Sm,
                    )
                }
                CategoryBreakdownCard(summary.byCategory, summary.budgets, summary.totalCents)
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            MoneySectionLabel("Transactions (${summary.transactions.size})")
            if (summary.transactions.isEmpty()) {
                NvStateBanner(
                    kind = NvStateKind.Empty,
                    title = "No transactions yet",
                    body = "No transactions in this period.",
                    mascot = Crew.Dana,
                )
            } else {
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    summary.transactions.forEachIndexed { index, tx ->
                        TransactionRow(tx)
                        if (index < summary.transactions.lastIndex) {
                            Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun MoneySectionLabel(text: String) {
    Text(
        text = text.uppercase(),
        style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
        color = Nv.text3,
        modifier = Modifier.padding(horizontal = 4.dp).semantics { heading() },
    )
}

@Composable
private fun MonthHeader(
    month: String,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
) {
    NvCard(contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp)) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier
                    .size(40.dp)
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button, onClick = onPrevious),
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.ChevronLeft, 18.dp, Nv.text2, contentDescription = "Previous month")
            }
            Text(
                text = month,
                style = NvType.title.tabular().copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
            )
            Box(
                Modifier
                    .size(40.dp)
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button, onClick = onNext),
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.ChevronRight, 18.dp, Nv.text2, contentDescription = "Next month")
            }
        }
    }
}

@Composable
private fun SpendingHeroCard(summary: MoneySummaryDto) {
    NvCard(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(InnerCardPadding),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(text = "Total Spent", style = NvType.meta, color = Nv.text3)
                Text(
                    text = formatCents(summary.totalCents),
                    style = NvType.kpi.copy(fontSize = 32.sp, lineHeight = 36.sp),
                    color = Nv.text,
                )
            }

            if (summary.incomeCents > ZERO_CENTS || summary.previousTotalCents > ZERO_CENTS) {
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(24.dp),
                ) {
                    if (summary.incomeCents > ZERO_CENTS) {
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(text = "Income", style = NvType.meta, color = Nv.text3)
                            Text(
                                text = formatCents(summary.incomeCents),
                                style = NvType.control.tabular().copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.accentText,
                            )
                        }
                    }
                    if (summary.previousTotalCents > ZERO_CENTS) {
                        val delta = summary.totalCents - summary.previousTotalCents
                        val percent = ((delta.toDouble() / summary.previousTotalCents) * PERCENT_MULTIPLIER).toLong()
                        val deltaText = if (delta >= ZERO_CENTS) "+$percent% vs last mo" else "$percent% vs last mo"
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(text = "Previous Month", style = NvType.meta, color = Nv.text3)
                            Text(
                                text = deltaText,
                                style = NvType.control.tabular().copy(fontWeight = FontWeight.SemiBold),
                                color = if (delta > ZERO_CENTS) Nv.danger else Nv.accentText,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun DailySpendingChart(byDay: List<DayTotalDto>) {
    val activeBarColor = Nv.accent
    val emptyBarColor = Nv.surface2
    val maxCents = byDay.maxOfOrNull { it.cents }?.coerceAtLeast(1L) ?: 1L

    NvCard(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(InnerCardPadding),
    ) {
        Box(Modifier.fillMaxWidth().height(ChartHeight)) {
            Canvas(Modifier.fillMaxSize()) {
                val totalBars = byDay.size
                if (totalBars == 0) return@Canvas

                val slotWidth = size.width / totalBars.toFloat()
                val barWidth = (slotWidth * (1f - BAR_SPACING_RATIO)).coerceAtLeast(2f)
                val spacing = slotWidth * BAR_SPACING_RATIO

                byDay.forEachIndexed { index, day ->
                    val barHeight = if (day.cents > ZERO_CENTS) {
                        ((day.cents.toFloat() / maxCents.toFloat()) * size.height).coerceAtLeast(6f)
                    } else {
                        4f
                    }
                    val left = index * slotWidth + (spacing / 2f)
                    val top = size.height - barHeight
                    val color = if (day.cents > ZERO_CENTS) activeBarColor else emptyBarColor

                    drawRoundRect(
                        color = color,
                        topLeft = Offset(left, top),
                        size = Size(barWidth, barHeight),
                        cornerRadius = CornerRadius(BAR_CORNER_RADIUS_PX, BAR_CORNER_RADIUS_PX),
                    )
                }
            }
        }
    }
}

@Composable
private fun CategoryBreakdownCard(
    categories: List<CategoryTotalDto>,
    budgets: List<BudgetDto>,
    totalCents: Long,
) {
    val budgetMap = remember(budgets) { budgets.associateBy { it.category } }

    NvCard(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(InnerCardPadding),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            categories.forEach { cat ->
                val budget = budgetMap[cat.category]
                val share = if (totalCents > ZERO_CENTS) {
                    ((cat.cents.toDouble() / totalCents.toDouble()) * PERCENT_MULTIPLIER).toInt()
                } else {
                    0
                }
                val overBudget = budget != null && cat.cents > budget.limitCents
                val progressFraction = if (budget != null && budget.limitCents > ZERO_CENTS) {
                    (cat.cents.toFloat() / budget.limitCents.toFloat()).coerceIn(0f, 1f)
                } else {
                    (share.toFloat() / 100f).coerceIn(0f, 1f)
                }

                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = cat.category,
                            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                            color = Nv.text,
                        )
                        Text(
                            text = "${formatCents(cat.cents)} ($share%)",
                            style = NvType.meta.tabular(),
                            color = Nv.text2,
                        )
                    }
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .height(5.dp)
                            .clip(NvShapes.pill)
                            .background(Nv.surface2)
                            .semantics { contentDescription = "${cat.category} progress" },
                    ) {
                        Box(
                            Modifier
                                .fillMaxWidth(progressFraction)
                                .fillMaxHeight()
                                .clip(NvShapes.pill)
                                .background(if (overBudget) Nv.danger else Nv.accent),
                        )
                    }
                    if (budget != null) {
                        Text(
                            text = "Budget: ${formatCents(budget.limitCents)}",
                            style = NvType.meta.tabular(),
                            color = if (overBudget) Nv.danger else Nv.text3,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun TransactionRow(tx: TransactionDto) {
    val isExpense = tx.kind != "income"
    val amountFormatted = if (isExpense) "-${formatCents(tx.amountCents)}" else "+${formatCents(tx.amountCents)}"

    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = InnerCardPadding, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(34.dp)
                .clip(NvShapes.sm)
                .background(Nv.surface2),
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.Wallet, 16.dp, if (isExpense) Nv.text2 else Nv.accentText)
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = tx.description.ifBlank { tx.category },
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
            )
            Text(
                text = "${tx.category} · ${tx.occurredAt.take(10)}",
                style = NvType.meta.tabular(),
                color = Nv.text3,
            )
        }
        Text(
            text = amountFormatted,
            style = NvType.control.tabular().copy(fontWeight = FontWeight.SemiBold),
            color = if (isExpense) Nv.text else Nv.accentText,
        )
    }
}

@Composable
private fun AddTransactionDialog(
    onDismiss: () -> Unit,
    onConfirm: (description: String, amount: String, category: String, kind: String, occurredAt: String) -> Unit,
    saving: Boolean,
) {
    var description by remember { mutableStateOf("") }
    var amount by remember { mutableStateOf("") }
    var category by remember { mutableStateOf("General") }
    var kind by remember { mutableStateOf("expense") }
    var occurredAt by remember { mutableStateOf("2026-10-19") }

    NvModalSurface(
        onDismiss = onDismiss,
        title = "Add Transaction",
    ) {
        NvSegmented(
            items = listOf(
                NvSegment("expense", "Expense"),
                NvSegment("income", "Income"),
            ),
            selectedId = kind,
            onSelect = { kind = it },
            modifier = Modifier.fillMaxWidth(),
        )
        NvInput(
            value = description,
            onValueChange = { description = it },
            label = "Description",
            placeholder = "e.g. Groceries",
        )
        NvInput(
            value = amount,
            onValueChange = { amount = it },
            label = "Amount",
            placeholder = "e.g. 12.50",
        )
        NvInput(
            value = category,
            onValueChange = { category = it },
            label = "Category",
            placeholder = "Food, Rent, Tech",
        )
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvButton(label = "Cancel", onClick = onDismiss, variant = NvButtonVariant.Ghost)
            NvButton(
                label = if (saving) "Saving…" else "Save",
                onClick = { if (amount.isNotBlank()) onConfirm(description, amount, category, kind, occurredAt) },
                variant = NvButtonVariant.Primary,
                enabled = !saving && amount.isNotBlank(),
                loading = saving,
            )
        }
    }
}

@Composable
private fun SetBudgetDialog(
    categories: List<String>,
    onDismiss: () -> Unit,
    onConfirm: (category: String, limit: String) -> Unit,
    saving: Boolean,
) {
    var category by remember { mutableStateOf(categories.firstOrNull() ?: "Food") }
    var limit by remember { mutableStateOf("") }

    NvModalSurface(
        onDismiss = onDismiss,
        title = "Set Budget",
    ) {
        NvInput(
            value = category,
            onValueChange = { category = it },
            label = "Category",
            placeholder = "Food, Transport...",
        )
        NvInput(
            value = limit,
            onValueChange = { limit = it },
            label = "Monthly Limit",
            placeholder = "e.g. 500",
        )
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NvButton(label = "Cancel", onClick = onDismiss, variant = NvButtonVariant.Ghost)
            NvButton(
                label = if (saving) "Saving…" else "Set",
                onClick = { if (limit.isNotBlank()) onConfirm(category, limit) },
                variant = NvButtonVariant.Primary,
                enabled = !saving && limit.isNotBlank(),
                loading = saving,
            )
        }
    }
}

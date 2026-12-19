package ai.nomi.app.screens.plan

import ai.nomi.app.screens.you.formatTokens
import ai.nomi.app.screens.you.toYouPlan
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvPlanCard
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.data.PlanOptionDto
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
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
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val PLAN_SCREEN_TAG = "plan-screen"

private val ScreenSide = 16.dp
private val ScreenGap = 16.dp
private val ScreenBottom = 24.dp
private val CardPad = 16.dp
private val CardGap = 10.dp

@Composable
fun PlanScreen(
    viewModel: PlanViewModel,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val uri = LocalUriHandler.current
    PlanContent(
        state = state,
        onBack = onBack,
        onRetry = viewModel::refresh,
        onUpgrade = { planId -> viewModel.upgrade(planId) { url -> runCatching { uri.openUri(url) } } },
        onJoinWaitlist = viewModel::joinWaitlist,
        modifier = modifier,
    )
}

@Composable
internal fun PlanContent(
    state: PlanUiState,
    onBack: () -> Unit,
    onRetry: () -> Unit,
    onUpgrade: (String) -> Unit,
    onJoinWaitlist: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var compareSheetOpen by remember { mutableStateOf(false) }
    val overview = state.overview
    val activePlans = remember(overview) {
        overview?.plans?.filter { it.isActive }?.sortedBy { it.sortOrder }.orEmpty()
    }
    val currentMonthlyTokens = overview?.monthlyTokens ?: state.brief?.plan?.monthlyTokens ?: 0L

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .statusBarsPadding()
            .testTag(PLAN_SCREEN_TAG),
    ) {
        Row(
            Modifier.fillMaxWidth().height(48.dp).padding(horizontal = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier
                    .heightIn(min = 44.dp)
                    .clip(NvShapes.pill)
                    .clickable(role = Role.Button, onClick = onBack)
                    .padding(start = 4.dp, end = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(2.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.ChevronLeft, 20.dp, Nv.text)
                Text(
                    text = "You",
                    style = NvType.body.copy(fontWeight = FontWeight.Medium),
                    color = Nv.text,
                    maxLines = 1,
                )
            }
            Spacer(Modifier.weight(1f))
        }

        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = ScreenBottom),
        ) {
            Text(
                text = "Plan & usage",
                style = NvType.kpi.copy(fontSize = 30.sp, lineHeight = 34.sp, letterSpacing = (-0.6).sp),
                color = Nv.text,
                modifier = Modifier
                    .padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 14.dp)
                    .semantics { heading() },
            )
            Column(
                Modifier.padding(horizontal = ScreenSide),
                verticalArrangement = Arrangement.spacedBy(ScreenGap),
            ) {
                if (state.error != null) {
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = "Couldn't load plans",
                        body = state.error,
                        actionLabel = if (activePlans.isEmpty()) "Try again" else null,
                        onAction = if (activePlans.isEmpty()) onRetry else null,
                    )
                }
                state.brief?.toYouPlan()?.let { plan ->
                    NvPlanCard(
                        planName = plan.plan,
                        progress = plan.used,
                        usageLabel = plan.caption,
                    )
                }
                if (activePlans.isNotEmpty()) {
                    NvButton(
                        label = "Compare plans",
                        onClick = { compareSheetOpen = true },
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Lg,
                        fullWidth = true,
                    )
                }
                if (state.loading) {
                    NvStateBanner(kind = NvStateKind.Loading, title = "Loading plans…")
                } else if (overview != null) {
                    activePlans.forEach { plan ->
                        PlanOptionCard(
                            plan = plan,
                            action = state.actions[plan.id] ?: resolvePlanAction(plan, overview.currentPlanId, currentMonthlyTokens, overview.checkoutAvailable, overview.waitlist),
                            busy = state.busyPlanId == plan.id,
                            onUpgrade = { onUpgrade(plan.id) },
                            onJoinWaitlist = { onJoinWaitlist(plan.id) },
                        )
                    }
                }
            }
        }
    }

    if (compareSheetOpen && overview != null) {
        NvModalSurface(
            onDismiss = { compareSheetOpen = false },
            title = "Compare plans",
        ) {
            activePlans.forEach { plan ->
                PlanOptionCard(
                    plan = plan,
                    action = state.actions[plan.id] ?: resolvePlanAction(plan, overview.currentPlanId, currentMonthlyTokens, overview.checkoutAvailable, overview.waitlist),
                    busy = state.busyPlanId == plan.id,
                    onUpgrade = { onUpgrade(plan.id) },
                    onJoinWaitlist = { onJoinWaitlist(plan.id) },
                )
            }
        }
    }
}

@Composable
private fun PlanOptionCard(
    plan: PlanOptionDto,
    action: PlanActionKind,
    busy: Boolean,
    onUpgrade: () -> Unit,
    onJoinWaitlist: () -> Unit,
) {
    val yours = action == PlanActionKind.Current
    val borderColor = if (yours) Nv.accent else Nv.border
    val fillColor = if (yours) Nv.accentSoft.copy(alpha = 0.45f) else Nv.surface
    val price = plan.promoPriceLabel ?: plan.priceLabel
    val promo = plan.promoLabel?.takeIf { it.isNotBlank() }
    val allowance = "${formatTokens(plan.monthlyTokens)} tokens/mo"

    Column(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = fillColor, borderColor = borderColor, showSpecular = true)
            .padding(CardPad),
        verticalArrangement = Arrangement.spacedBy(CardGap),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier.weight(1f, fill = false),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = plan.name,
                    style = NvType.title.copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                )
                if (yours) {
                    NvBadge(label = "YOUR PLAN", tone = NvBadgeTone.Accent, dot = true)
                } else if (promo != null) {
                    NvBadge(label = promo, tone = NvBadgeTone.Accent)
                }
            }
            if (price.isNotBlank()) {
                Text(
                    text = price,
                    style = NvType.title.tabular().copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                )
            }
        }
        val subtitle = listOfNotNull(allowance, plan.description.takeIf { it.isNotBlank() }).joinToString(" · ")
        Text(
            text = subtitle,
            style = NvType.meta.tabular(),
            color = Nv.text2,
        )
        if (plan.features.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                plan.features.forEach { feature ->
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(Lucide.Check, 14.dp, Nv.accentText)
                        Text(
                            text = feature,
                            style = NvType.body,
                            color = Nv.text2,
                        )
                    }
                }
            }
        }
        when (action) {
            PlanActionKind.Upgrade -> NvButton(
                label = if (busy) "Opening checkout…" else "Upgrade to ${plan.name}",
                onClick = onUpgrade,
                enabled = !busy,
                loading = busy,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
            )
            PlanActionKind.PaymentsClosed -> Text(
                text = "Payments closed",
                style = NvType.meta,
                color = Nv.text3,
            )
            PlanActionKind.JoinWaitlist -> NvButton(
                label = if (busy) "Joining…" else "Join waitlist",
                onClick = onJoinWaitlist,
                enabled = !busy,
                loading = busy,
                variant = NvButtonVariant.Secondary,
                size = NvButtonSize.Lg,
                fullWidth = true,
            )
            PlanActionKind.OnWaitlist -> NvBadge(label = "On waitlist", tone = NvBadgeTone.Accent, dot = true)
            PlanActionKind.Current, PlanActionKind.None -> Unit
        }
    }
}

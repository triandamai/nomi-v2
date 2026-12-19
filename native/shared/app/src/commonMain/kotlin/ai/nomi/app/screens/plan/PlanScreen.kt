package ai.nomi.app.screens.plan

import ai.nomi.app.screens.you.formatTokens
import ai.nomi.app.screens.you.toYouPlan
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.DsTag
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.TagKind
import ai.nomi.designsystem.ds.mobile.LargeTitle
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import ai.nomi.designsystem.ds.mobile.PhoneButton
import ai.nomi.designsystem.ds.mobile.PhoneButtonVariant
import ai.nomi.designsystem.ds.settings.PhonePlanCard
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.data.PlanOptionDto
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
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
            .background(Ds.bg)
            .statusBarsPadding()
            .testTag(PLAN_SCREEN_TAG),
    ) {
        PhoneBackBar("You", onBack)
        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = ScreenBottom),
        ) {
            LargeTitle("Plan & usage")
            Column(
                Modifier.padding(horizontal = ScreenSide),
                verticalArrangement = Arrangement.spacedBy(ScreenGap),
            ) {
                if (state.error != null) {
                    ErrorCallout(state.error)
                }
                state.brief?.toYouPlan()?.let { plan ->
                    PhonePlanCard(plan.plan, plan.used, plan.caption)
                }
                if (activePlans.isNotEmpty()) {
                    PhoneButton(
                        label = "Compare plans",
                        onClick = { compareSheetOpen = true },
                        variant = PhoneButtonVariant.Secondary,
                    )
                }
                if (state.loading) {
                    Box(Modifier.fillMaxWidth().padding(vertical = 32.dp), contentAlignment = Alignment.Center) {
                        DsSpinner(24.dp, Ds.text3)
                    }
                } else if (activePlans.isEmpty() && state.error != null) {
                    DsButton("Try again", onRetry, variant = DsButtonVariant.Ghost)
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

    DsBottomSheet(compareSheetOpen, { compareSheetOpen = false }, "Compare plans") {
        if (overview != null) {
            Column(
                Modifier.fillMaxWidth().padding(horizontal = ScreenSide, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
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
    val borderColor = if (yours) Ds.accent else Ds.border
    val price = plan.promoPriceLabel ?: plan.priceLabel
    val promo = plan.promoLabel?.takeIf { it.isNotBlank() }
    val allowance = "${formatTokens(plan.monthlyTokens)} tokens/mo"
    Column(
        Modifier
            .fillMaxWidth()
            .clip(DsShapes.xl)
            .background(Ds.surface)
            .border(Hairline, borderColor, DsShapes.xl)
            .padding(CardPad),
        verticalArrangement = Arrangement.spacedBy(CardGap),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsText(plan.name, Ds.title, Ds.text, weight = FontWeight.SemiBold)
                if (yours) {
                    DsTag(TagKind.Go, "YOUR PLAN")
                } else if (promo != null) {
                    DsTag(TagKind.Go, promo)
                }
            }
            if (price.isNotBlank()) {
                DsText(price, Ds.title, Ds.text, weight = FontWeight.SemiBold)
            }
        }
        val subtitle = listOfNotNull(allowance, plan.description.takeIf { it.isNotBlank() }).joinToString(" · ")
        DsText(subtitle, Ds.ui, Ds.text2)
        if (plan.features.isNotEmpty()) {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                plan.features.forEach { feature ->
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(Lucide.Check, 14.dp, Ds.accent)
                        DsText(feature, Ds.ui, Ds.text2)
                    }
                }
            }
        }
        when (action) {
            PlanActionKind.Upgrade -> PhoneButton(
                label = if (busy) "Opening checkout…" else "Upgrade to ${plan.name}",
                onClick = onUpgrade,
                enabled = !busy,
                variant = PhoneButtonVariant.Primary,
            )
            PlanActionKind.PaymentsClosed -> DsText("Payments closed", Ds.caption, Ds.text3)
            PlanActionKind.JoinWaitlist -> PhoneButton(
                label = if (busy) "Joining…" else "Join waitlist",
                onClick = onJoinWaitlist,
                enabled = !busy,
                variant = PhoneButtonVariant.Secondary,
            )
            PlanActionKind.OnWaitlist -> Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Check, 14.dp, Ds.accent)
                DsText("On waitlist", Ds.caption, Ds.text2)
            }
            PlanActionKind.Current, PlanActionKind.None -> Unit
        }
    }
}

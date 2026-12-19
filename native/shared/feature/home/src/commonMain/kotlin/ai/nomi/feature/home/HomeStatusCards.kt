package ai.nomi.feature.home

import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.agentIdentity
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvCardElevation
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.HomeSummaryDto
import ai.nomi.network.OutItemDto
import ai.nomi.network.PlanItemDto
import ai.nomi.network.TodayItemDto
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

private val CardPadding = 18.dp
private val CardGap = 14.dp
private val ContentGap = 12.dp
private val ItemAvatar = 28.dp
private val ProgressHeight = 5.dp

@Composable
fun HomeStatusCards(
    summary: HomeSummaryDto,
    onOpenReminders: () -> Unit,
    onOpenPlans: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val isWide = maxWidth >= 840.dp
        if (isWide) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(CardGap),
            ) {
                OutCard(
                    items = summary.whileYouWereOut,
                    total = summary.whileYouWereOutTotal,
                    onOpenChat = onOpenChat,
                    modifier = Modifier.weight(1f),
                )
                TodayCard(
                    items = summary.today,
                    total = summary.todayTotal,
                    onOpenReminders = onOpenReminders,
                    modifier = Modifier.weight(1f),
                )
                PlansCard(
                    items = summary.plans,
                    total = summary.plansTotal,
                    onOpenPlans = onOpenPlans,
                    onOpenChat = onOpenChat,
                    modifier = Modifier.weight(1f),
                )
            }
        } else {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(CardGap),
            ) {
                OutCard(
                    items = summary.whileYouWereOut,
                    total = summary.whileYouWereOutTotal,
                    onOpenChat = onOpenChat,
                    modifier = Modifier.fillMaxWidth(),
                )
                TodayCard(
                    items = summary.today,
                    total = summary.todayTotal,
                    onOpenReminders = onOpenReminders,
                    modifier = Modifier.fillMaxWidth(),
                )
                PlansCard(
                    items = summary.plans,
                    total = summary.plansTotal,
                    onOpenPlans = onOpenPlans,
                    onOpenChat = onOpenChat,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
    }
}

@Composable
private fun StatusCardHeader(
    title: String,
    total: Int,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.weight(1f),
        ) {
            Text(
                text = title,
                style = NvType.title,
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (total > 0) {
                NvBadge(label = total.toString(), tone = NvBadgeTone.Neutral)
            }
        }
        if (actionLabel != null && onAction != null) {
            NvButton(
                label = actionLabel,
                onClick = onAction,
                variant = NvButtonVariant.Ghost,
                size = NvButtonSize.Sm,
            )
        }
    }
}

@Composable
private fun OutCard(
    items: List<OutItemDto>,
    total: Int,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    StatusCardContainer(modifier) {
        StatusCardHeader(title = "While you were out", total = total)
        if (items.isEmpty()) {
            Text(
                text = "Nothing moved while you were away.",
                style = NvType.body,
                color = Nv.text3,
            )
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items.forEach { item ->
                    val sid = item.sessionId
                    val clickModifier = if (sid != null) {
                        Modifier.clickable(role = Role.Button) { onOpenChat(sid) }
                    } else {
                        Modifier
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(NvShapes.md)
                            .then(clickModifier)
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        AgentShape(agentIdentity(item.agent), ItemAvatar)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = item.title,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (item.detail.isNotBlank()) {
                                Text(
                                    text = item.detail,
                                    style = NvType.meta,
                                    color = Nv.text2,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                        if (item.kind == "needs_you") {
                            NvBadge(label = "Needs you", tone = NvBadgeTone.Warn, dot = true)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TodayCard(
    items: List<TodayItemDto>,
    total: Int,
    onOpenReminders: () -> Unit,
    modifier: Modifier = Modifier,
) {
    StatusCardContainer(modifier) {
        StatusCardHeader(
            title = "Today",
            total = total,
            actionLabel = "Reminders",
            onAction = onOpenReminders,
        )
        if (items.isEmpty()) {
            Text(
                text = "No reminders or routines due today.",
                style = NvType.body,
                color = Nv.text3,
            )
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items.forEach { item ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(NvShapes.md)
                            .clickable(role = Role.Button, onClick = onOpenReminders)
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        AgentShape(agentIdentity(item.agent), ItemAvatar)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = item.label,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val meta = if (item.recurrence != null) "Due today · ${item.recurrence}" else "Due today"
                            Text(
                                text = meta,
                                style = NvType.meta.tabular(),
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
private fun PlansCard(
    items: List<PlanItemDto>,
    total: Int,
    onOpenPlans: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    StatusCardContainer(modifier) {
        StatusCardHeader(
            title = "Plans in progress",
            total = total,
            actionLabel = "All plans",
            onAction = onOpenPlans,
        )
        if (items.isEmpty()) {
            Text(
                text = "No active plans or to-do lists right now.",
                style = NvType.body,
                color = Nv.text3,
            )
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                items.forEach { item ->
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(NvShapes.md)
                            .clickable(role = Role.Button) { onOpenChat(item.sessionId) }
                            .padding(vertical = 4.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = item.title,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f),
                            )
                            if (item.total > 0) {
                                Text(
                                    text = "${item.done}/${item.total}",
                                    style = NvType.meta.tabular(),
                                    color = Nv.text2,
                                )
                            }
                        }
                        if (item.total > 0) {
                            val progress = (item.done.toFloat() / item.total.toFloat()).coerceIn(0f, 1f)
                            Box(
                                Modifier
                                    .fillMaxWidth()
                                    .height(ProgressHeight)
                                    .clip(NvShapes.pill)
                                    .background(Nv.surface2),
                            ) {
                                Box(
                                    Modifier
                                        .fillMaxHeight()
                                        .fillMaxWidth(progress)
                                        .clip(NvShapes.pill)
                                        .background(Nv.accent),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun StatusCardContainer(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    NvCard(
        modifier = modifier,
        elevation = NvCardElevation.Flat,
        shape = NvShapes.lg,
        contentPadding = PaddingValues(CardPadding),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(ContentGap)) {
            content()
        }
    }
}

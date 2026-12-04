package ai.nomi.feature.home

import ai.nomi.designsystem.component.NomiButton
import ai.nomi.designsystem.component.NomiButtonSize
import ai.nomi.designsystem.component.NomiButtonVariant
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.agentIdentity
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
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import ai.nomi.feature.home.resources.Res
import ai.nomi.feature.home.resources.home_all_plans
import ai.nomi.feature.home.resources.home_due_today
import ai.nomi.feature.home.resources.home_due_today_repeat
import ai.nomi.feature.home.resources.home_plans
import ai.nomi.feature.home.resources.home_plans_empty
import ai.nomi.feature.home.resources.home_reminders
import ai.nomi.feature.home.resources.home_today
import ai.nomi.feature.home.resources.home_today_empty
import ai.nomi.feature.home.resources.home_while_out
import ai.nomi.feature.home.resources.home_while_out_empty
import org.jetbrains.compose.resources.stringResource

private val CardRadius = 24.dp
private val CardPadding = 20.dp
private val CardGap = 14.dp
private val ContentGap = 12.dp
private val ItemAvatar = 28.dp

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun HomeStatusCards(
    summary: HomeSummaryDto,
    onOpenReminders: () -> Unit,
    onOpenPlans: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val minWidth = 280.dp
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
private fun OutCard(
    items: List<OutItemDto>,
    total: Int,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    StatusCardContainer(modifier) {
        Text(
            text = stringResource(Res.string.home_while_out),
            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
            color = MaterialTheme.colorScheme.onSurface,
        )
        if (items.isEmpty()) {
            Text(
                text = stringResource(Res.string.home_while_out_empty),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items.forEach { item ->
                    val sid = item.sessionId
                    val clickModifier = if (sid != null) {
                        Modifier
                            .clickable { onOpenChat(sid) }
                            .semantics { this.role = Role.Button }
                    } else Modifier
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .then(clickModifier)
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        AgentShape(agentIdentity(item.agent), ItemAvatar)
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = item.title,
                                style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (item.detail.isNotBlank()) {
                                Text(
                                    text = item.detail,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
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
private fun TodayCard(
    items: List<TodayItemDto>,
    total: Int,
    onOpenReminders: () -> Unit,
    modifier: Modifier = Modifier,
) {
    StatusCardContainer(modifier) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = stringResource(Res.string.home_today),
                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                color = MaterialTheme.colorScheme.onSurface,
            )
            NomiButton(
                onClick = onOpenReminders,
                variant = NomiButtonVariant.Text,
                size = NomiButtonSize.Small,
            ) {
                Text(stringResource(Res.string.home_reminders))
            }
        }
        if (items.isEmpty()) {
            Text(
                text = stringResource(Res.string.home_today_empty),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items.forEach { item ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .clickable(onClick = onOpenReminders)
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        AgentShape(agentIdentity(item.agent), ItemAvatar)
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = item.label,
                                style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val meta = item.recurrence?.let { stringResource(Res.string.home_due_today_repeat, it) } ?: stringResource(Res.string.home_due_today)
                            Text(
                                text = meta,
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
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
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = stringResource(Res.string.home_plans),
                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                color = MaterialTheme.colorScheme.onSurface,
            )
            NomiButton(
                onClick = onOpenPlans,
                variant = NomiButtonVariant.Text,
                size = NomiButtonSize.Small,
            ) {
                Text(stringResource(Res.string.home_all_plans))
            }
        }
        if (items.isEmpty()) {
            Text(
                text = stringResource(Res.string.home_plans_empty),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items.forEach { item ->
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .clickable { onOpenChat(item.sessionId) }
                            .padding(vertical = 4.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = item.title,
                                style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f),
                            )
                            if (item.total > 0) {
                                Text(
                                    text = "${item.done}/${item.total}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                        if (item.total > 0) {
                            val progress = (item.done.toFloat() / item.total.toFloat()).coerceIn(0f, 1f)
                            LinearProgressIndicator(
                                progress = { progress },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(4.dp)),
                            )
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
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(CardRadius))
            .background(MaterialTheme.colorScheme.surfaceContainerLowest)
            .padding(CardPadding),
        verticalArrangement = Arrangement.spacedBy(ContentGap),
    ) {
        content()
    }
}

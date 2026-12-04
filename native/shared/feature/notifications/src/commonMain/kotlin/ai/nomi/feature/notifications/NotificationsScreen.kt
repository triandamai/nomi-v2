package ai.nomi.feature.notifications

import ai.nomi.designsystem.ds.DsMotion
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import ai.nomi.designsystem.ds.DsSegmented
import ai.nomi.designsystem.ds.EmptyState
import ai.nomi.designsystem.ds.SegmentOption
import ai.nomi.designsystem.ds.SegmentedSurface
import ai.nomi.designsystem.ds.SkeletonRow
import ai.nomi.designsystem.icon.Lucide

import ai.nomi.designsystem.i18n.timeAgo
import ai.nomi.data.NotificationItem
import ai.nomi.designsystem.component.NomiButton
import ai.nomi.designsystem.component.NomiButtonSize
import ai.nomi.designsystem.component.NomiButtonVariant
import ai.nomi.designsystem.component.NomiFilterChip
import ai.nomi.designsystem.component.NomiListPanel
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.component.NomiRow
import ai.nomi.designsystem.layout.NomiTabPage
import ai.nomi.designsystem.shape.AgentIdentity
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.shape.agentIdentity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.time.Clock
import ai.nomi.feature.notifications.resources.Res
import ai.nomi.feature.notifications.resources.inbox_empty_all
import ai.nomi.feature.notifications.resources.inbox_empty_promo
import ai.nomi.feature.notifications.resources.inbox_empty_read
import ai.nomi.feature.notifications.resources.inbox_empty_unread
import ai.nomi.feature.notifications.resources.inbox_filter_all
import ai.nomi.feature.notifications.resources.inbox_filter_promo
import ai.nomi.feature.notifications.resources.inbox_filter_read
import ai.nomi.feature.notifications.resources.inbox_filter_unread
import ai.nomi.feature.notifications.resources.inbox_loading
import ai.nomi.feature.notifications.resources.inbox_mark_all_read
import ai.nomi.feature.notifications.resources.inbox_show
import ai.nomi.feature.notifications.resources.inbox_title
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource

const val NOTIFICATIONS_SCREEN_TAG = "notifications-screen"

private const val SKELETON_ROWS = 3
private val RowAvatarSize = 36.dp
private val EmptyAvatarSize = 64.dp
private val EmptyVerticalPadding = 36.dp
private val EmptyHorizontalPadding = 14.dp
private val EmptyGap = 12.dp
private val FilterGap = 8.dp
private val ListBottomPadding = 20.dp

enum class NotificationFilter(val label: StringResource, val emptyMessage: StringResource) {
    All(Res.string.inbox_filter_all, Res.string.inbox_empty_all),
    Unread(Res.string.inbox_filter_unread, Res.string.inbox_empty_unread),
    Read(Res.string.inbox_filter_read, Res.string.inbox_empty_read),
    Promo(Res.string.inbox_filter_promo, Res.string.inbox_empty_promo),
}

/** Tapping a notification marks it read and hands its link (if any) to [onOpenLink]. */
@Composable
fun NotificationsScreen(
    viewModel: NotificationsViewModel,
    onOpenLink: (link: String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val items by viewModel.items.collectAsStateWithLifecycle()
    NotificationsContent(
        items,
        onOpen = { item ->
            if (item.readAt == null) viewModel.markRead(item.id)
            item.link?.let(onOpenLink)
        },
        onMarkAllRead = viewModel::markAllRead,
        modifier = modifier,
    )
}

/** The inbox: the display title, filter chips, then notices as rows with crew shapes; unread ones read bolder. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NotificationsContent(
    items: List<NotificationItem>?,
    onOpen: (NotificationItem) -> Unit,
    onMarkAllRead: () -> Unit,
    modifier: Modifier = Modifier,
    nowMs: Long = Clock.System.now().toEpochMilliseconds(),
) {
    var filter by rememberSaveable { mutableStateOf(NotificationFilter.All) }
    val filtered = remember(items, filter) {
        items?.let { all ->
            when (filter) {
                NotificationFilter.All -> all
                NotificationFilter.Unread -> all.filter { it.readAt == null }
                NotificationFilter.Read -> all.filter { it.readAt != null }
                NotificationFilter.Promo -> all.filter { it.kind == "promo" }
            }
        }
    }

    NomiTabPage(
        title = stringResource(Res.string.inbox_title),
        modifier = modifier.testTag(NOTIFICATIONS_SCREEN_TAG),
        actions = {
            if (items.orEmpty().any { it.readAt == null }) {
                NomiButton(onClick = onMarkAllRead, variant = NomiButtonVariant.Tonal, size = NomiButtonSize.Small) { Text(stringResource(Res.string.inbox_mark_all_read)) }
            }
        },
    ) {
        if (items != null) {
            val all = items
            DsSegmented(
                stringResource(Res.string.inbox_show),
                NotificationFilter.entries.map { entry ->
                    val count = when (entry) {
                        NotificationFilter.All -> all.size
                        NotificationFilter.Unread -> all.count { it.readAt == null }
                        NotificationFilter.Read -> all.count { it.readAt != null }
                        NotificationFilter.Promo -> all.count { it.kind == "promo" }
                    }
                    SegmentOption(entry.name, stringResource(entry.label), count.toString())
                },
                filter.name,
                { filter = NotificationFilter.valueOf(it) },
                surface = SegmentedSurface.Surface,
                // Four views with counts outgrow a phone: the control scrolls sideways rather than wrapping.
                modifier = Modifier.horizontalScroll(rememberScrollState()),
            )
        }

        when {
            filtered == null -> repeat(SKELETON_ROWS) { SkeletonRow(if (it == 0) stringResource(Res.string.inbox_loading) else "") }
            filtered.isEmpty() -> EmptyState(Lucide.Inbox, stringResource(filter.label), stringResource(filter.emptyMessage))
            else -> NomiListPanel(Modifier.padding(bottom = ListBottomPadding)) {
                LazyColumn(Modifier.fillMaxWidth().clip(MaterialTheme.shapes.large)) {
                    items(filtered, key = { it.id }) { item ->
                        val unread = item.readAt == null
                        NomiRow(
                            title = item.title,
                            line = item.body,
                            meta = timeAgo(item.createdAt, nowMs),
                            emphasized = unread,
                            onClick = { onOpen(item) },
                            modifier = Modifier.animateItem(fadeInSpec = DsMotion.effects(), placementSpec = DsMotion.spatial(), fadeOutSpec = DsMotion.fast()),
                            leading = { AgentShape(kindIdentity(item.kind), RowAvatarSize) },
                        )
                    }
                }
            }
        }
    }
}

/** Mirrors `KIND` in `frontend/src/routes/(app)/notifications/+page.svelte`. */
private fun kindIdentity(kind: String): AgentIdentity = when (kind) {
    "subscription" -> agentIdentity("supervisor")
    "quota" -> agentIdentity("money")
    "promo" -> agentIdentity("reminders")
    "deploy", "project" -> agentIdentity("coding")
    else -> NomiIdentity
}

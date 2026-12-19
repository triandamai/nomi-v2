package ai.nomi.feature.notifications

import ai.nomi.core.timeAgo
import ai.nomi.data.NotificationItem
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvChoiceChips
import ai.nomi.designsystem.v4.NvInboxRow
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTopBar
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.clickable
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.time.Clock

const val NOTIFICATIONS_SCREEN_TAG = "notifications-screen"

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val PhoneGap = 14.dp
private val DesktopGap = 18.dp
private val BottomPad = 28.dp
private const val SKELETON_ROWS = 3

enum class NotificationFilter(val label: String, val emptyMessage: String) {
    All("All", "You're all caught up."),
    Unread("Unread", "Nothing unread right now."),
    Read("Read", "No read notifications yet."),
    Promo("Promo", "No promotions yet."),
}

@Composable
fun NotificationsScreen(
    viewModel: NotificationsViewModel,
    onOpenLink: (link: String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val items by viewModel.items.collectAsStateWithLifecycle()
    NotificationsContent(
        items = items,
        onOpen = { item ->
            if (item.readAt == null) viewModel.markRead(item.id)
            item.link?.let(onOpenLink)
        },
        onMarkAllRead = viewModel::markAllRead,
        modifier = modifier,
    )
}

@Composable
fun NotificationsContent(
    items: List<NotificationItem>?,
    onOpen: (NotificationItem) -> Unit,
    onMarkAllRead: () -> Unit,
    modifier: Modifier = Modifier,
    nowMs: Long = Clock.System.now().toEpochMilliseconds(),
    error: String? = null,
    onRetry: (() -> Unit)? = null,
) {
    val phone = isPhoneLayout()
    val padH = if (phone) PhonePadH else DesktopPadH
    val gap = if (phone) PhoneGap else DesktopGap
    val safePad = if (phone) Modifier.statusBarsPadding() else Modifier.safeDrawingPadding()

    var filter by rememberSaveable { mutableStateOf(NotificationFilter.All) }
    val unreadCount = remember(items) { items?.count { it.readAt == null } ?: 0 }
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

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .then(safePad)
            .testTag(NOTIFICATIONS_SCREEN_TAG),
    ) {
        NvTopBar(
            title = "Inbox",
            subtitle = when {
                items == null && error == null -> null
                unreadCount > 0 -> "$unreadCount unread"
                else -> "All caught up"
            },
            frosted = true,
            trailing = {
                if (unreadCount > 0) {
                    NvButton(
                        label = "Mark all read",
                        onClick = onMarkAllRead,
                        variant = NvButtonVariant.Secondary,
                        size = NvButtonSize.Sm,
                        leadingIcon = Lucide.Check,
                    )
                }
            },
        )

        Box(
            Modifier.weight(1f).fillMaxWidth(),
            contentAlignment = Alignment.TopCenter,
        ) {
            Column(
                Modifier
                    .widthIn(max = ContentMaxWidth)
                    .fillMaxWidth()
                    .padding(start = padH, end = padH, top = gap, bottom = BottomPad),
                verticalArrangement = Arrangement.spacedBy(gap),
            ) {
                if (items != null) {
                    NvChoiceChips(
                        items = NotificationFilter.entries.map { entry ->
                            val count = when (entry) {
                                NotificationFilter.All -> items.size
                                NotificationFilter.Unread -> items.count { it.readAt == null }
                                NotificationFilter.Read -> items.count { it.readAt != null }
                                NotificationFilter.Promo -> items.count { it.kind == "promo" }
                            }
                            NvSegment(id = entry.name, label = entry.label, badge = count)
                        },
                        selectedId = filter.name,
                        onSelect = { filter = NotificationFilter.valueOf(it) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }

                when {
                    error != null && items == null -> NvStateBanner(
                        kind = NvStateKind.Error,
                        title = "Couldn't load your inbox",
                        body = error,
                        actionLabel = if (onRetry != null) "Retry" else null,
                        onAction = onRetry,
                    )
                    filtered == null -> Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        repeat(SKELETON_ROWS) { index ->
                            NvStateBanner(
                                kind = NvStateKind.Loading,
                                title = if (index == 0) "Loading your inbox…" else "Loading",
                            )
                        }
                    }
                    filtered.isEmpty() -> NvStateBanner(
                        kind = NvStateKind.Empty,
                        title = filter.label,
                        body = filter.emptyMessage,
                        mascot = Crew.Kala,
                    )
                    else -> NvCard(
                        modifier = Modifier.fillMaxWidth(),
                        contentPadding = PaddingValues(0.dp),
                    ) {
                        LazyColumn(Modifier.fillMaxWidth()) {
                            itemsIndexed(filtered, key = { _, item -> item.id }) { index, item ->
                                val read = item.readAt != null
                                Column(Modifier.fillMaxWidth().animateItem()) {
                                    NvInboxRow(
                                        title = item.title,
                                        body = item.body,
                                        timeLabel = timeAgo(item.createdAt, nowMs),
                                        checked = read,
                                        onToggleCheck = { onOpen(item) },
                                        crew = kindCrew(item.kind),
                                        actionLabel = if (item.link != null) "Open" else null,
                                        onAction = if (item.link != null) { { onOpen(item) } } else null,
                                        read = read,
                                        modifier = Modifier.clickable(role = Role.Button) { onOpen(item) },
                                    )
                                    if (index < filtered.lastIndex) {
                                        Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun kindCrew(kind: String): Crew = when (kind) {
    "subscription" -> Crew.Supervisor
    "quota" -> Crew.Dana
    "promo" -> Crew.Kala
    "deploy", "project" -> Crew.Koda
    else -> Crew.Nomi
}

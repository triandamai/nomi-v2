package ai.nomi.feature.chats

import ai.nomi.core.UNTITLED_CHAT
import ai.nomi.core.timeAgo
import ai.nomi.data.Session
import ai.nomi.designsystem.ds.ChatListShimmer
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvCrewRow
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvSegmented
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTopBar
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.time.Clock

const val CHATS_SCREEN_TAG = "chats-screen"

private const val SKELETON_ROWS = 3
private const val FILTER_ALL = "all"
private const val FILTER_UNREAD = "unread"
private const val NO_MESSAGES = "No messages yet"
private const val ROOM_TAG = "Room"
private val RefreshIndicatorSize = 16.dp
private val IconButtonSize = 36.dp
private val CoarseTouchSize = 44.dp
private val NewChatCircleSize = 34.dp
private val ControlsPadX = 14.dp
private val ControlsPadY = 10.dp
private val ControlsGap = 8.dp
private val ListPadX = 10.dp
private val ListPadY = 10.dp
private val ListBottomPadding = 20.dp
private val RowGap = 4.dp
private val BannerPad = 16.dp

/** [selectedId] highlights the chat open next to the list on wide windows. */
@Composable
fun ChatsScreen(
    viewModel: ChatsViewModel,
    onOpenChat: (sessionId: String) -> Unit,
    modifier: Modifier = Modifier,
    selectedId: String? = null,
    onNewChat: (() -> Unit)? = null,
) {
    val chats by viewModel.chats.collectAsStateWithLifecycle()
    val refreshing by viewModel.refreshing.collectAsStateWithLifecycle()
    ChatsContent(chats, refreshing, viewModel::refresh, onOpenChat, modifier, selectedId, onNewChat = onNewChat)
}

/** v4 crew/chats list with top bar actions, search, All/Unread segmented filter, and bare-mascot rows. */
@Composable
fun ChatsContent(
    chats: List<Session>?,
    refreshing: Boolean,
    onRefresh: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
    selectedId: String? = null,
    nowMs: Long = Clock.System.now().toEpochMilliseconds(),
    onNewChat: (() -> Unit)? = null,
) {
    var query by rememberSaveable { mutableStateOf("") }
    var filter by rememberSaveable { mutableStateOf(FILTER_ALL) }
    val unreadCount = remember(chats) { chats?.count { it.unread } ?: 0 }
    val filtered = remember(chats, query, filter) {
        if (chats == null) return@remember null
        val byRead = if (filter == FILTER_UNREAD) chats.filter { it.unread } else chats
        val needle = query.trim().lowercase()
        if (needle.isEmpty()) byRead
        else byRead.filter {
            it.title.lowercase().contains(needle) || it.lastMessagePreview.lowercase().contains(needle)
        }
    }
    val touchSize = if (isPhoneLayout() || NomiTheme.coarsePointer) CoarseTouchSize else IconButtonSize

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .safeDrawingPadding()
            .testTag(CHATS_SCREEN_TAG),
    ) {
        NvTopBar(
            title = "Chats",
            frosted = true,
            trailing = {
                if (refreshing) {
                    Box(
                        Modifier.size(touchSize).semantics { contentDescription = "Refreshing" },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsSpinner(size = RefreshIndicatorSize, tint = Nv.text3)
                    }
                } else {
                    Box(
                        Modifier
                            .size(touchSize)
                            .clip(NvShapes.sm)
                            .clickable(role = Role.Button, onClick = onRefresh)
                            .semantics { contentDescription = "Refresh" },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(Lucide.Refresh, 16.dp, Nv.text2)
                    }
                }
                if (onNewChat != null) {
                    Box(
                        Modifier
                            .size(touchSize)
                            .clip(CircleShape)
                            .clickable(role = Role.Button, onClick = onNewChat)
                            .semantics { contentDescription = "New chat" },
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(
                            Modifier
                                .size(NewChatCircleSize)
                                .clip(CircleShape)
                                .background(Nv.accent),
                            contentAlignment = Alignment.Center,
                        ) {
                            DsIcon(Lucide.Plus, 16.dp, Nv.accentInk)
                        }
                    }
                }
            },
        )

        val stage = when {
            chats == null -> 0
            chats.isEmpty() -> 1
            else -> 2
        }
        val enter = fadeIn(NvMotion.tween<Float>(NvMotion.baseMs))
        val exit = fadeOut(NvMotion.tween<Float>(NvMotion.fastMs))
        AnimatedContent(
            targetState = stage,
            transitionSpec = { enter togetherWith exit },
            modifier = Modifier.weight(1f).fillMaxWidth(),
            label = "chats-list-stage",
        ) { shownStage ->
            when (shownStage) {
                0 -> Box(Modifier.fillMaxSize().padding(top = ControlsPadY)) {
                    ChatListShimmer(rows = SKELETON_ROWS * 2, label = "Loading chats")
                }
                1 -> Box(Modifier.fillMaxSize().padding(BannerPad)) {
                    NvStateBanner(
                        kind = NvStateKind.Empty,
                        title = "No chats yet",
                        body = "Start one with New chat. Every conversation with the crew lands here.",
                        actionLabel = if (onNewChat != null) "New chat" else null,
                        onAction = onNewChat,
                    )
                }
                else -> Column(Modifier.fillMaxSize()) {
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .background(Nv.bg)
                            .padding(horizontal = ControlsPadX, vertical = ControlsPadY),
                        verticalArrangement = Arrangement.spacedBy(ControlsGap),
                    ) {
                        NvInput(
                            value = query,
                            onValueChange = { query = it },
                            placeholder = "Search chats…",
                            leadingIcon = Lucide.Search,
                            trailing = if (query.isNotEmpty()) {
                                {
                                    Box(
                                        Modifier
                                            .size(28.dp)
                                            .clip(NvShapes.xs)
                                            .clickable(role = Role.Button) { query = "" }
                                            .semantics { contentDescription = "Clear search" },
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        DsIcon(Lucide.X, 14.dp, Nv.text3)
                                    }
                                }
                            } else {
                                null
                            },
                            singleLine = true,
                        )
                        NvSegmented(
                            items = listOf(
                                NvSegment(id = FILTER_ALL, label = "All"),
                                NvSegment(id = FILTER_UNREAD, label = "Unread", badge = unreadCount),
                            ),
                            selectedId = filter,
                            onSelect = { filter = it },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                    val shown = filtered.orEmpty()
                    if (shown.isEmpty()) {
                        val hasQuery = query.trim().isNotEmpty()
                        Box(Modifier.fillMaxWidth().padding(BannerPad)) {
                            NvStateBanner(
                                kind = NvStateKind.Empty,
                                title = if (hasQuery) "Nothing matches" else "All caught up",
                                body = if (hasQuery) {
                                    "No chat's title or last message has \"$query\"."
                                } else {
                                    "No unread chats right now."
                                },
                                actionLabel = if (hasQuery) "Clear search" else "Show all",
                                onAction = if (hasQuery) ({ query = "" }) else ({ filter = FILTER_ALL }),
                            )
                        }
                    } else {
                        LazyColumn(
                            modifier = Modifier.weight(1f).fillMaxWidth(),
                            contentPadding = PaddingValues(
                                start = ListPadX,
                                end = ListPadX,
                                top = ListPadY,
                                bottom = ListBottomPadding,
                            ),
                            verticalArrangement = Arrangement.spacedBy(RowGap),
                        ) {
                            items(shown, key = { it.id }) { session ->
                                NvCrewRow(
                                    title = session.title.ifEmpty { UNTITLED_CHAT },
                                    preview = session.lastMessagePreview.ifBlank { NO_MESSAGES },
                                    crew = listOf(Crew.Nomi),
                                    timeLabel = timeAgo(session.updatedAt, nowMs),
                                    onClick = { onOpenChat(session.id) },
                                    modifier = Modifier.animateItem(
                                        fadeInSpec = NvMotion.tween<Float>(NvMotion.baseMs),
                                        placementSpec = DsMotion.spatial(),
                                        fadeOutSpec = NvMotion.tween<Float>(NvMotion.fastMs),
                                    ),
                                    roleTag = if (session.projectId != null) ROOM_TAG else null,
                                    unreadCount = if (session.unread) 1 else 0,
                                    selected = session.id == selectedId,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

package ai.nomi.feature.chat

import ai.nomi.data.ActivityRepository
import ai.nomi.data.AgentActivity
import ai.nomi.data.ChatState
import ai.nomi.data.MESSAGE_STATUS_FAILED
import ai.nomi.data.MESSAGE_STATUS_SENDING
import ai.nomi.data.Message
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.blinkAlpha
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.semantics
import kotlinx.coroutines.launch
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsDialog
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsSheetTiles
import ai.nomi.designsystem.ds.LiveStep
import ai.nomi.designsystem.ds.MessageUser
import ai.nomi.designsystem.ds.SendStatus
import ai.nomi.designsystem.ds.SheetTile
import ai.nomi.designsystem.ds.chat.DateDivider
import ai.nomi.designsystem.ds.chat.DeleteReplyDialog
import ai.nomi.designsystem.ds.chat.FeedbackSent
import ai.nomi.designsystem.ds.chat.RegenerateChoice
import ai.nomi.designsystem.ds.chat.ReplyFeedback
import ai.nomi.designsystem.ds.chat.ReplyStatus
import ai.nomi.designsystem.ds.chat.ReplyText
import ai.nomi.designsystem.ds.mobile.ActionBar
import ai.nomi.designsystem.ds.mobile.SheetRow
import ai.nomi.designsystem.ds.thread.AgentReply
import ai.nomi.designsystem.ds.thread.PhoneDislikeSheet
import ai.nomi.designsystem.ds.thread.PhoneMessageBubble
import ai.nomi.designsystem.ds.thread.PhonePendingMessage
import ai.nomi.designsystem.ds.thread.Prose
import ai.nomi.designsystem.ds.thread.ReplyBar
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.feature.chat.blocks.ContentBlock
import ai.nomi.feature.chat.blocks.MessageBlocks
import ai.nomi.feature.chat.blocks.parseContentBlocks
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.minus
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock
import kotlin.time.Instant
import ai.nomi.designsystem.ds.thread.Dislike as PenDislike

private const val ROLE_USER = "user"
private const val FALLBACK_AGENT = "Nomi"
private const val MINUTES_PAD = 2
private const val MONTH_CHARS = 3
private const val ONE_DAY = 1
private const val NOT_SENT = "not sent"
private const val RETRY = "Retry"
/** `draft_discard`. */
private const val DISCARD = "Discard"
/** `mine_sheet_title`, `mine_copy`. */
private const val MINE_TITLE = "Your message"
private const val MINE_COPY = "Copy text"
private const val MORE_LABEL = "More"
private const val LIFTED_ALPHA = 0f
private const val SHOWN_ALPHA = 1f
private val NoteGap = 6.dp
private val NoteGlyph = 12.dp
private val CaretGap = 2.dp
private val CaretLift = 4.dp
private val CaretWidth = 8.dp
private val CaretHeight = 16.dp

/** How long a sent dislike waits for the server's answer before the form is left as it was. */
private const val DISLIKE_WAIT_MS = 30_000L

/** `gap-6` on a phone, `gap-8` on a desktop: what sits between the thread's turns. */
internal val PhoneTurnGap = 24.dp
internal val DeskTurnGap = 32.dp
private val UserStackGap = 6.dp
private val ReplyStackGap = 12.dp

/** Blocks the crew posts on its own (next-step buttons, a failed run): no copy, share or rating for them. */
private fun isStatusOnly(blocks: List<ContentBlock>): Boolean =
    blocks.isNotEmpty() && blocks.all {
        it is ContentBlock.RunFailed || (it is ContentBlock.View && it.view is ai.nomi.feature.chat.views.ChatView.Suggestions)
    }

/** Follow-up items when [message] is a standalone suggestions notice, else null. */
private fun standaloneSuggestions(message: Message): List<String>? {
    if (message.role == ROLE_USER) return null
    val blocks = parseContentBlocks(message.contentJson)
    if (blocks.isEmpty() || !blocks.all { it is ContentBlock.View && it.view is ai.nomi.feature.chat.views.ChatView.Suggestions }) return null
    return blocks.flatMap { ((it as ContentBlock.View).view as ai.nomi.feature.chat.views.ChatView.Suggestions).items }
}

/** `RegenerateMenu`'s choices on a phone, as the web's regenerate sheet lists them. */
private val RegenerateRows: List<Triple<RegenerateStyle, NomiGlyph, String>> = listOf(
    Triple(RegenerateStyle.Again, Lucide.Refresh, "Try again"),
    Triple(RegenerateStyle.Shorter, Lucide.Minimize, "Shorter"),
    Triple(RegenerateStyle.Longer, Lucide.Maximize, "More detail"),
    Triple(RegenerateStyle.List, Lucide.List, "As a list"),
)

/** One row of the thread, in order. */
internal sealed interface ThreadRow {
    val key: String

    data class Day(val label: String, override val key: String) : ThreadRow
    data class User(val message: Message) : ThreadRow { override val key get() = message.id }

    /** A reply (or thinking still waiting for one); [latest] once nothing came after it, [answered] once the person replied. */
    data class Reply(val entry: ThreadEntry, val latest: Boolean, val answered: Boolean) : ThreadRow { override val key get() = entry.message.id }
    data class Suggestions(override val key: String, val items: List<String>) : ThreadRow
    data class Streaming(val turnJobId: String, val text: String, val agentType: String?) : ThreadRow { override val key get() = turnJobId }
    data class Working(val agent: AgentActivity?) : ThreadRow { override val key get() = WORKING_KEY }
}

private const val WORKING_KEY = "working"

/** The thread's rows: a day's divider where a day starts (a phone's thread of one day has none), each turn, the turn on its way. */
internal fun threadRows(chat: ChatState, timeZone: TimeZone, phone: Boolean): List<ThreadRow> {
    val working = chat.activeAgent != null || chat.draft != null
    val entries = groupThinking(chat.messages)
    val lastUserIndex = entries.indexOfLast { it.message.role == ROLE_USER }
    val days = entries.map { dayOf(it.message.createdAt, timeZone) }
    val dividers = !phone || days.distinct().size > ONE_DAY
    val rows = mutableListOf<ThreadRow>()
    entries.forEachIndexed { i, entry ->
        val suggestions = standaloneSuggestions(entry.message)
        if (suggestions != null) {
            if (i > lastUserIndex && !working && suggestions.isNotEmpty()) {
                rows += ThreadRow.Suggestions(entry.message.id, suggestions)
            }
            return@forEachIndexed
        }
        if (dividers && days[i] != days.getOrNull(i - 1)) rows += ThreadRow.Day(dayLabel(days[i], timeZone), "day-${days[i]}")
        rows += if (entry.message.role == ROLE_USER) {
            ThreadRow.User(entry.message)
        } else {
            ThreadRow.Reply(entry, latest = i > lastUserIndex && !working, answered = i < lastUserIndex)
        }
    }
    val lastReplyText = (rows.lastOrNull() as? ThreadRow.Reply)?.entry?.takeUnless { it.thinkingOnly }?.message?.content?.trim()
    val draftText = chat.draft?.text?.trim()
    val duplicateDraft = !draftText.isNullOrEmpty() && lastReplyText != null &&
        (lastReplyText == draftText || draftText.startsWith(lastReplyText))
    if (!duplicateDraft) {
        chat.draft?.let { rows += ThreadRow.Streaming(it.turnJobId, it.text, chat.activeAgent?.agentType) }
    }
    if (working && chat.draft == null) rows += ThreadRow.Working(chat.activeAgent)
    return rows
}

/** What's being deleted, and how the dialog names it (null: the person's own message). */
internal data class Deleting(val messageId: String, val name: String?)

/** A phone sheet a reply opened: its actions, how to regenerate it, or what went wrong with it. */
internal sealed interface ReplySheet {
    val message: Message

    data class Actions(override val message: Message, val name: String, val time: String, val latest: Boolean, val liked: Boolean) : ReplySheet
    data class Regenerate(override val message: Message) : ReplySheet
    data class Dislike(override val message: Message) : ReplySheet

    /** Your own message's sheet (Message controls, step 3), its bubble lifted over the scrim; [failed] adds Discard. */
    data class Mine(override val message: Message, val time: String, val failed: Boolean) : ReplySheet
}

/** What the thread has open over it: a delete to confirm, a phone sheet. */
@Stable
internal class ThreadState {
    var deleting by mutableStateOf<Deleting?>(null)
    var sheet by mutableStateOf<ReplySheet?>(null)
}

@Composable
internal fun rememberThreadState(): ThreadState = remember { ThreadState() }

/**
 * Waits for a dislike just sent to settle in [feedback]; true once the server took it. Called right after the send,
 * before the screen has recomposed, so the state it sees first is the one from before: it waits for any new state that
 * isn't sending, however quickly sending came and went.
 */
internal suspend fun awaitDislike(feedback: State<Map<String, ReplyFeedbackState>>, messageId: String): Boolean {
    val before = feedback.value[messageId]
    return withTimeoutOrNull(DISLIKE_WAIT_MS) {
        snapshotFlow { feedback.value[messageId] }.first { it !== before && it?.sending != true }
    }?.sentWithChat != null
}

@Composable
internal fun ThreadRowView(
    row: ThreadRow,
    phone: Boolean,
    working: Boolean,
    timeZone: TimeZone,
    approvals: Map<String, ApprovalState>,
    onResolveApproval: (messageId: String, approve: Boolean, remember: Boolean) -> Unit,
    onSendAnswer: ((String) -> Unit)?,
    onRetrySend: (String) -> Unit,
    onDiscardSend: (String) -> Unit,
    feedback: Map<String, ReplyFeedbackState>,
    dislikeSettled: suspend (String) -> Boolean,
    replies: ReplyHandlers,
    state: ThreadState,
) {
    when (row) {
        is ThreadRow.Day -> DateDivider(row.label)
        is ThreadRow.User -> {
            val time = clock(row.message.createdAt, timeZone)
            UserTurn(
                row.message, phone, time,
                onRetry = { onRetrySend(row.message.id) },
                onDiscard = { onDiscardSend(row.message.id) },
                onDelete = { state.deleting = Deleting(row.message.id, name = null) },
                onMore = { state.sheet = ReplySheet.Mine(row.message, time, row.message.status == MESSAGE_STATUS_FAILED) },
                lifted = (state.sheet as? ReplySheet.Mine)?.message?.id == row.message.id,
            )
        }
        is ThreadRow.Reply -> ReplyTurn(
            row, phone, working, timeZone, approvals[row.entry.message.id],
            { approve, remember -> onResolveApproval(row.entry.message.id, approve, remember) },
            onSendAnswer, feedback[row.entry.message.id] ?: ReplyFeedbackState(), dislikeSettled, replies, state,
        )
        is ThreadRow.Suggestions -> ai.nomi.feature.chat.blocks.FollowUpsBlock(
            ai.nomi.feature.chat.views.ChatView.Suggestions(title = null, items = row.items),
            answered = false,
            onSend = onSendAnswer,
        )
        is ThreadRow.Streaming -> {
            val name = row.agentType?.let(::agentName) ?: FALLBACK_AGENT
            AgentReply(Crew.forAgentType(row.agentType), name, phone = phone) {
                // The reply as it streams in, with the blinking caret where the next words land; a phone's at its 16.
                if (phone) PhoneStreaming(row.text) else ReplyText(row.text, status = ReplyStatus.Streaming)
            }
        }
        is ThreadRow.Working -> {
            val crew = Crew.forAgentType(row.agent?.agentType)
            val activity = row.agent?.let { phaseActivity(it.phase, it.detail) } ?: "working"
            AgentReply(crew, crew.displayName, phone = phone) { LiveStep("${crew.displayName} is $activity…") }
        }
    }
}

/** A phone's reply as it streams: the phone's body in text, the accent caret after it. */
@Composable
private fun PhoneStreaming(text: String) {
    Row(verticalAlignment = Alignment.Bottom) {
        DsText(text, Ds.phone, Ds.text, Modifier.weight(1f, fill = false).semantics { liveRegion = LiveRegionMode.Polite })
        Box(Modifier.padding(start = CaretGap, bottom = CaretLift).size(CaretWidth, CaretHeight).alpha(blinkAlpha()).background(Ds.accent))
    }
}

/** An agent type as a name while its reply streams (the stored message later carries the real display name). */
private fun agentName(agentType: String): String =
    if (agentType == ActivityRepository.UNKNOWN_AGENT_TYPE || agentType == "chitchat") FALLBACK_AGENT
    else agentType.replace('_', ' ').replaceFirstChar { it.uppercase() }

/** Who a reply is from (`crewIdOf`): the crew member its display name names, else the one its agent type is. */
internal fun crewOf(message: Message): Crew =
    Crew.entries.firstOrNull { it.displayName.equals(message.agentDisplayName?.trim(), ignoreCase = true) } ?: Crew.forAgentType(message.agentType)

/**
 * The person's message. On a phone: its files, then the bubble, or the pending bubble with what happened under it
 * (not sent, with Retry; on its way, just the bubble). On a desktop: `MessageUser` with its files above, the time, and
 * retry and discard while it isn't sent, delete once it is.
 */
@Composable
private fun UserTurn(
    message: Message,
    phone: Boolean,
    time: String,
    onRetry: () -> Unit,
    onDiscard: () -> Unit,
    onDelete: () -> Unit,
    onMore: () -> Unit,
    lifted: Boolean,
) {
    val sending = message.status == MESSAGE_STATUS_SENDING
    val failed = message.status == MESSAGE_STATUS_FAILED
    val split = remember(message.content) { splitAttachments(message.content) }
    if (phone) {
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(UserStackGap)) {
            if (split.files.isNotEmpty()) MessageAttachments(split.files, phone = true)
            if (split.text.isNotEmpty()) {
                // A long press opens your message's sheet; its place stays, empty, while the bubble is lifted over it.
                Box(
                    Modifier
                        .alpha(if (lifted) LIFTED_ALPHA else SHOWN_ALPHA)
                        .pointerInput(onMore) { detectTapGestures(onLongPress = { onMore() }) }
                        .semantics { onLongClick(MORE_LABEL) { onMore(); true } },
                ) {
                    // On its way it's the plain bubble (online sends are quick); only a send that failed says so.
                    if (failed) PhonePendingMessage(split.text, failed = true, onRetry, onDiscard) else PhoneMessageBubble(split.text)
                }
            } else if (failed) {
                FailedFilesNote(onRetry, onDiscard)
            }
        }
        return
    }
    MessageUser(
        text = split.text,
        modifier = Modifier.fillMaxWidth(),
        status = when {
            failed -> SendStatus.Failed
            sending -> SendStatus.Sending
            else -> SendStatus.Sent
        },
        time = time,
        onRetry = if (failed) onRetry else null,
        onDiscard = if (failed) onDiscard else null,
        onDelete = if (failed || sending) null else onDelete,
        above = if (split.files.isNotEmpty()) ({ MessageAttachments(split.files) }) else null,
    )
}

/** A message of files alone that wasn't sent: the note in danger, with Retry and Discard (there's no bubble to hold them). */
@Composable
private fun FailedFilesNote(onRetry: () -> Unit, onDiscard: () -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(NoteGap), verticalAlignment = Alignment.CenterVertically) {
        DsIcon(Lucide.Alert, NoteGlyph, Ds.danger)
        DsText(NOT_SENT, Ds.label, Ds.danger)
        DsButton(RETRY, onRetry, variant = DsButtonVariant.Ghost)
        DsButton(DISCARD, onDiscard, variant = DsButtonVariant.GhostDanger)
    }
}

/**
 * A reply in `AgentReply`: how it got there, the prose or its blocks, then its actions — the `ReplyBar` on a desktop,
 * the phone's `ActionBar` (with More opening the reply's sheet).
 */
@Composable
private fun ReplyTurn(
    row: ThreadRow.Reply,
    phone: Boolean,
    working: Boolean,
    timeZone: TimeZone,
    approval: ApprovalState?,
    onResolveApproval: (approve: Boolean, remember: Boolean) -> Unit,
    onSendAnswer: ((String) -> Unit)?,
    feedback: ReplyFeedbackState,
    dislikeSettled: suspend (String) -> Boolean,
    replies: ReplyHandlers,
    state: ThreadState,
) {
    val entry = row.entry
    val message = entry.message
    val blocks = remember(message.contentJson) { parseContentBlocks(message.contentJson) }
    val steps = remember(message.stepsJson) { parseReplySteps(message.stepsJson) }
    val statusOnly = isStatusOnly(blocks)
    val author = message.agentDisplayName ?: message.agentType ?: FALLBACK_AGENT
    val name = message.agentDisplayName ?: message.agentType?.let(::agentName) ?: FALLBACK_AGENT
    val time = clock(message.createdAt, timeZone)
    AgentReply(crewOf(message), name, meta = time, phone = phone) {
        ActivityDisclosure(entry.thinking, steps, live = entry.thinkingOnly && working)
        if (entry.thinkingOnly) return@AgentReply
        if (blocks.isEmpty()) {
            Prose(message.content, phone = phone)
        } else {
            MessageBlocks(
                blocks, author, message.content, approval, onResolveApproval,
                answered = row.answered, onSend = onSendAnswer, timeZone = timeZone, phone = phone,
            )
        }
        if (statusOnly) return@AgentReply
        val rated = when (message.myFeedback) {
            RATING_UP -> ReplyFeedback.Liked
            RATING_DOWN -> ReplyFeedback.Disliked
            else -> null
        }
        if (phone) {
            Column(verticalArrangement = Arrangement.spacedBy(ReplyStackGap)) {
                ActionBar(
                    text = message.content,
                    feedback = rated,
                    onLike = { replies.rate(message.id, if (rated == ReplyFeedback.Liked) null else RATING_UP) },
                    onDislike = { if (rated == ReplyFeedback.Disliked) replies.rate(message.id, null) else state.sheet = ReplySheet.Dislike(message) },
                    onShare = { replies.share(message.id) {} },
                    onMore = { state.sheet = ReplySheet.Actions(message, name, time, row.latest, rated == ReplyFeedback.Liked) },
                )
                feedback.sentWithChat?.let { FeedbackSent(withChat = it) }
            }
        } else {
            ReplyBar(
                text = message.content,
                onFeedback = { value ->
                    replies.rate(message.id, when (value) { ReplyFeedback.Liked -> RATING_UP; ReplyFeedback.Disliked -> RATING_DOWN; null -> null })
                    true
                },
                onDislike = { dislike ->
                    replies.sendDislike(message.id, dislike.toFeature())
                    dislikeSettled(message.id)
                },
                feedback = rated,
                onRegenerate = if (row.latest) ({ style -> replies.regenerate(message.id, style.toFeature()) }) else null,
                onShare = { replies.share(message.id) {} },
                onDelete = { state.deleting = Deleting(message.id, name) },
            )
        }
    }
}

private fun PenDislike.toFeature() = Dislike(reasons.map { DislikeReason.entries[it.ordinal] }, note, includeChat)

private fun RegenerateChoice.Style.toFeature() = RegenerateStyle.entries[ordinal]

/** What opens over the thread: deleting a reply or a message, and on a phone a reply's sheets. */
@Composable
internal fun ThreadOverlays(
    phone: Boolean,
    state: ThreadState,
    replies: ReplyHandlers,
    onDiscardSend: (String) -> Unit,
    dislikeSettled: suspend (String) -> Boolean,
) {
    state.deleting?.let { target ->
        val dismiss = { state.deleting = null }
        val delete = { replies.delete(target.messageId); dismiss() }
        if (target.name != null) {
            DeleteReplyDialog(true, target.name, onDelete = delete, onDismiss = dismiss)
        } else {
            // The web has no copy for this (en.json only has delete_reply_*), so it's ours: the person's message goes with the crew's reply to it.
            DsDialog(
                open = true,
                onDismiss = dismiss,
                title = "Delete this message?",
                description = "It's removed from the chat, and the crew's reply to it goes too. This can't be undone.",
                actions = {
                    DsButton("Cancel", dismiss, variant = DsButtonVariant.Ghost)
                    DsButton("Delete", delete, variant = DsButtonVariant.Danger)
                },
            )
        }
    }
    if (!phone) return
    val clipboard = LocalClipboardManager.current
    val close = { state.sheet = null }
    val actions = state.sheet as? ReplySheet.Actions
    // A reply's sheet (Like & dislike, step 1): the quick tiles, then what else it can do.
    DsBottomSheet(actions != null, close, "Reply", subtitle = actions?.let { "${it.name} · ${it.time}" }) {
        if (actions != null) {
            val message = actions.message
            DsSheetTiles(
                listOf(
                    SheetTile(Lucide.ThumbsUp, "Good", pressed = actions.liked) { replies.rate(message.id, if (actions.liked) null else RATING_UP); close() },
                    SheetTile(Lucide.ThumbsDown, "Bad") { state.sheet = ReplySheet.Dislike(message) },
                    SheetTile(Lucide.Copy, "Copy") { clipboard.setText(AnnotatedString(message.content)); close() },
                    SheetTile(Lucide.Share, "Share") { replies.share(message.id) {}; close() },
                ),
            )
            if (actions.latest) SheetRow(Lucide.Refresh, "Regenerate", { state.sheet = ReplySheet.Regenerate(message) })
            DsRule()
            SheetRow(Lucide.Trash, "Delete reply", { close(); state.deleting = Deleting(message.id, actions.name) }, danger = true)
        }
    }
    val regenerate = state.sheet as? ReplySheet.Regenerate
    DsBottomSheet(regenerate != null, close, "Regenerate", subtitle = "Each result is kept as a version") {
        if (regenerate != null) {
            RegenerateRows.forEach { (style, icon, label) -> SheetRow(icon, label, { replies.regenerate(regenerate.message.id, style); close() }) }
        }
    }
    val dislike = state.sheet as? ReplySheet.Dislike
    val scope = rememberCoroutineScope()
    PhoneDislikeSheet(
        open = dislike != null,
        onSend = { reasons, note, includeChat ->
            dislike?.let { target ->
                replies.sendDislike(target.message.id, Dislike(reasons.map { reason -> DislikeReason.entries[reason.ordinal] }, note, includeChat))
                // The sheet stays, with what was picked, until the server took it; a failure leaves it to send again.
                scope.launch {
                    if (dislikeSettled(target.message.id) && state.sheet == target) {
                        replies.closeDislike(target.message.id)
                        close()
                    }
                }
            }
        },
        onClose = {
            dislike?.let { replies.closeDislike(it.message.id) }
            close()
        },
    )
    val mine = state.sheet as? ReplySheet.Mine
    val mineText = mine?.let { splitAttachments(it.message.content).text }.orEmpty()
    DsBottomSheet(
        mine != null, close, MINE_TITLE, subtitle = mine?.time,
        lifted = if (mineText.isNotEmpty()) ({ PhoneMessageBubble(mineText, lifted = true) }) else null,
    ) {
        if (mine != null) {
            SheetRow(Lucide.Copy, MINE_COPY, { clipboard.setText(AnnotatedString(mineText)); close() })
            if (mine.failed) SheetRow(Lucide.Trash, DISCARD, { onDiscardSend(mine.message.id); close() }, danger = true)
        }
    }
}

private fun dayOf(epochMs: Long, timeZone: TimeZone): LocalDate = Instant.fromEpochMilliseconds(epochMs).toLocalDateTime(timeZone).date

/** "Today", "Yesterday", or the date ("12 Nov"), as the thread's day dividers say it. */
private fun dayLabel(day: LocalDate, timeZone: TimeZone): String {
    val today = Clock.System.now().toLocalDateTime(timeZone).date
    return when (day) {
        today -> "Today"
        today.minus(ONE_DAY, DateTimeUnit.DAY) -> "Yesterday"
        else -> "${day.day} ${day.month.name.take(MONTH_CHARS).lowercase().replaceFirstChar { it.uppercase() }}"
    }
}

private fun clock(epochMs: Long, timeZone: TimeZone): String {
    val local = Instant.fromEpochMilliseconds(epochMs).toLocalDateTime(timeZone)
    return "${local.hour}:${local.minute.toString().padStart(MINUTES_PAD, '0')}"
}

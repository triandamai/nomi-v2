package ai.nomi.feature.chat

import ai.nomi.data.AgentActivity
import ai.nomi.data.ChatState
import ai.nomi.data.MESSAGE_STATUS_FAILED
import ai.nomi.data.MESSAGE_STATUS_SENDING
import ai.nomi.data.Message
import ai.nomi.designsystem.ds.CopyGlyph
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsDialog
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsSheetTiles
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.SheetTile
import ai.nomi.designsystem.ds.blinkAlpha
import ai.nomi.designsystem.ds.chat.DateDivider
import ai.nomi.designsystem.ds.chat.DeleteReplyDialog
import ai.nomi.designsystem.ds.chat.FeedbackSent
import ai.nomi.designsystem.ds.chat.RegenerateChoice
import ai.nomi.designsystem.ds.chat.ReplyFeedback
import ai.nomi.designsystem.ds.chat.ReplyStatus
import ai.nomi.designsystem.ds.chat.ReplyText
import ai.nomi.designsystem.ds.mobile.SheetRow
import ai.nomi.designsystem.ds.rememberCopier
import ai.nomi.designsystem.ds.thread.PHONE_BUBBLE_TAG
import ai.nomi.designsystem.ds.thread.PhoneDislikeSheet
import ai.nomi.designsystem.ds.thread.Prose
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvShimmerText
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.feature.chat.blocks.ContentBlock
import ai.nomi.feature.chat.blocks.MessageBlocks
import ai.nomi.feature.chat.blocks.parseContentBlocks
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.minus
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock
import kotlin.time.Instant

private const val ROLE_USER = "user"
private const val FALLBACK_AGENT = "Nomi"
private const val MINUTES_PAD = 2
private const val MONTH_CHARS = 3
private const val ONE_DAY = 1
private const val NOT_SENT = "not sent"
private const val SENDING = "sending…"
private const val RETRY = "Retry"
private const val DISCARD = "Discard"
private const val MINE_TITLE = "Your message"
private const val MINE_COPY = "Copy text"
private const val MORE_LABEL = "More"
private const val LIFTED_ALPHA = 0f
private const val SHOWN_ALPHA = 1f
private const val UNSENT_ALPHA = 0.72f
private val NoteGap = 6.dp
private val NoteGlyph = 12.dp
private val CaretGap = 2.dp
private val CaretLift = 4.dp
private val CaretWidth = 7.dp
private val CaretHeight = 16.dp
private val PhoneBubbleShape = RoundedCornerShape(16.dp)
private val RolePillShape = RoundedCornerShape(5.dp)
private val DeskBubbleMax = 560.dp
private val PhoneBubbleMax = 296.dp
private val SmallIconTouchDesk = 24.dp
private val SmallIconTouchCoarse = 36.dp

private const val DISLIKE_WAIT_MS = 30_000L

internal val PhoneTurnGap = 24.dp
internal val DeskTurnGap = 28.dp
private val UserStackGap = 6.dp
private val ReplyStackGap = 11.dp
private val PhoneReplyGap = 10.dp

private fun crewRole(agent: Crew): String = when (agent) {
    Crew.Nomi -> "Assistant"
    Crew.Koda -> "Builder"
    Crew.Dana -> "Money"
    Crew.Kala -> "Time"
    Crew.Rena -> "Planner"
    Crew.Tara -> "Content"
    Crew.Maya -> "Media"
    Crew.Raga -> "Health"
    Crew.Personality -> "Voice"
    Crew.Supervisor -> "Lead"
    Crew.Iris -> "Research"
    Crew.Sora -> "Analyst"
}

private fun isStatusOnly(blocks: List<ContentBlock>): Boolean =
    blocks.isNotEmpty() && blocks.all {
        it is ContentBlock.RunFailed || (it is ContentBlock.View && it.view is ai.nomi.feature.chat.views.ChatView.Suggestions)
    }

private fun standaloneSuggestions(message: Message): List<String>? {
    if (message.role == ROLE_USER) return null
    val blocks = parseContentBlocks(message.contentJson)
    if (blocks.isEmpty() || !blocks.all { it is ContentBlock.View && it.view is ai.nomi.feature.chat.views.ChatView.Suggestions }) return null
    return blocks.flatMap { ((it as ContentBlock.View).view as ai.nomi.feature.chat.views.ChatView.Suggestions).items }
}

private val RegenerateRows: List<Triple<RegenerateStyle, NomiGlyph, String>> = listOf(
    Triple(RegenerateStyle.Again, Lucide.Refresh, "Try again"),
    Triple(RegenerateStyle.Shorter, Lucide.Minimize, "Shorter"),
    Triple(RegenerateStyle.Longer, Lucide.Maximize, "More detail"),
    Triple(RegenerateStyle.List, Lucide.List, "As a list"),
)

internal sealed interface ThreadRow {
    val key: String

    data class Day(val label: String, override val key: String) : ThreadRow
    data class User(val message: Message) : ThreadRow { override val key get() = message.id }
    data class Reply(val entry: ThreadEntry, val latest: Boolean, val answered: Boolean) : ThreadRow { override val key get() = entry.message.id }
    data class Suggestions(override val key: String, val items: List<String>) : ThreadRow
    data class Streaming(
        val turnJobId: String,
        val text: String,
        val agentType: String?,
        val thinking: String? = null,
        val liveSteps: List<ReplyStep> = emptyList(),
    ) : ThreadRow { override val key get() = turnJobId }
    data class Working(
        val agent: AgentActivity?,
        val thinking: String? = null,
        val liveSteps: List<ReplyStep> = emptyList(),
    ) : ThreadRow { override val key get() = WORKING_KEY }
}

private const val WORKING_KEY = "working"

internal fun threadRows(chat: ChatState, timeZone: TimeZone, phone: Boolean): List<ThreadRow> {
    val working = chat.activeAgent != null || chat.draft != null || !chat.liveThinking.isNullOrBlank()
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
    val liveThought = chat.liveThinking?.takeIf { it.isNotBlank() }
    val liveReplySteps = chat.liveSteps.map { step ->
        val tool = when {
            step.phase == "running_command" -> "run_command"
            !step.detail.isNullOrBlank() -> step.detail!!
            else -> step.phase
        }
        val detail = step.subject?.takeIf { it.isNotBlank() }
            ?: step.detail?.takeIf { step.phase == "running_command" }
        ReplyStep(tool = tool, detail = detail, ok = true, output = null)
    }
    if (!duplicateDraft) {
        chat.draft?.let { rows += ThreadRow.Streaming(it.turnJobId, it.text, chat.activeAgent?.agentType, liveThought, liveReplySteps) }
    }
    if (working && chat.draft == null) rows += ThreadRow.Working(chat.activeAgent, liveThought, liveReplySteps)
    return rows
}

internal data class Deleting(val messageId: String, val name: String?)

internal sealed interface ReplySheet {
    val message: Message

    data class Actions(override val message: Message, val name: String, val time: String, val latest: Boolean, val liked: Boolean) : ReplySheet
    data class Regenerate(override val message: Message) : ReplySheet
    data class Dislike(override val message: Message) : ReplySheet
    data class Mine(override val message: Message, val time: String, val failed: Boolean) : ReplySheet
}

@Stable
internal class ThreadState {
    var deleting by mutableStateOf<Deleting?>(null)
    var sheet by mutableStateOf<ReplySheet?>(null)
}

@Composable
internal fun rememberThreadState(): ThreadState = remember { ThreadState() }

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
            val crew = Crew.forAgentType(row.agentType)
            val (cleanText, inlineSuggestions) = splitInlineSuggestions(row.text, streaming = true)
            V4AgentTurn(crew, name, meta = null, phone = phone, working = true) {
                if (!row.thinking.isNullOrBlank() || row.liveSteps.isNotEmpty()) {
                    ActivityDisclosure(listOfNotNull(row.thinking), row.liveSteps, live = false)
                }
                if (cleanText.isNotBlank()) {
                    if (phone) PhoneStreaming(cleanText) else ReplyText(cleanText, status = ReplyStatus.Streaming)
                }
                if (inlineSuggestions.isNotEmpty()) {
                    ai.nomi.feature.chat.blocks.FollowUpsBlock(
                        ai.nomi.feature.chat.views.ChatView.Suggestions(title = null, items = inlineSuggestions),
                        answered = false,
                        onSend = onSendAnswer,
                    )
                }
            }
        }
        is ThreadRow.Working -> {
            val crew = Crew.forAgentType(row.agent?.agentType)
            val activity = row.agent?.let { phaseActivity(it.phase, it.detail) } ?: "working"
            val subject = row.agent?.subject?.takeIf { it.isNotBlank() }
            val line = buildString {
                append(crew.displayName)
                append(" is ")
                append(activity)
                if (subject != null) {
                    append(" · ")
                    append(subject)
                }
                append("…")
            }
            V4AgentTurn(crew, crew.displayName, meta = null, phone = phone, working = true) {
                if (!row.thinking.isNullOrBlank() || row.liveSteps.isNotEmpty()) {
                    ActivityDisclosure(listOfNotNull(row.thinking), row.liveSteps, live = true)
                }
                NvShimmerText(
                    text = line,
                    style = NvType.meta.copy(color = Nv.text2),
                    active = true,
                )
            }
        }
    }
}

@Composable
private fun PhoneStreaming(text: String) {
    Row(verticalAlignment = Alignment.Bottom) {
        BasicText(
            text = text,
            style = NvType.body.copy(fontSize = 16.sp, lineHeight = 23.sp, color = Nv.text),
            modifier = Modifier.weight(1f, fill = false).semantics { liveRegion = LiveRegionMode.Polite },
        )
        Box(
            Modifier
                .padding(start = CaretGap, bottom = CaretLift)
                .size(CaretWidth, CaretHeight)
                .alpha(blinkAlpha())
                .background(Nv.accent, RoundedCornerShape(2.dp)),
        )
    }
}

private val InlineSuggestRegex = Regex("<suggest>(.*?)</suggest>", setOf(RegexOption.IGNORE_CASE, RegexOption.DOT_MATCHES_ALL))
private val TrailingOpenSuggestRegex = Regex("<suggest\\b[^>]*>.*$", setOf(RegexOption.IGNORE_CASE, RegexOption.DOT_MATCHES_ALL))
private val TrailingPartialOpenTag = Regex("<s(?:u(?:g(?:g(?:e(?:s(?:t)?)?)?)?)?)?$", RegexOption.IGNORE_CASE)

internal fun splitInlineSuggestions(text: String, streaming: Boolean = false): Pair<String, List<String>> {
    if (!text.contains('<')) return text to emptyList()
    val items = mutableListOf<String>()
    val seen = HashSet<String>()
    var stripped = InlineSuggestRegex.replace(text) { match ->
        val candidate = match.groupValues[1].trim()
        if (candidate.isNotEmpty() && items.size < 3 && seen.add(candidate.lowercase())) {
            items += candidate
        }
        ""
    }
    if (streaming) {
        stripped = TrailingOpenSuggestRegex.replace(stripped, "")
        stripped = TrailingPartialOpenTag.replace(stripped, "")
    }
    return stripped.trimEnd() to items
}

private const val UNKNOWN_AGENT_TYPE = "unknown"

/** An agent type as a name while its reply streams (the stored message later carries the real display name). */
private fun agentName(agentType: String): String =
    if (agentType == UNKNOWN_AGENT_TYPE || agentType == "chitchat") FALLBACK_AGENT
    else agentType.replace('_', ' ').replaceFirstChar { it.uppercase() }

internal fun crewOf(message: Message): Crew =
    Crew.entries.firstOrNull { it.displayName.equals(message.agentDisplayName?.trim(), ignoreCase = true) } ?: Crew.forAgentType(message.agentType)

@Composable
private fun V4AgentTurn(
    agent: Crew,
    name: String,
    meta: String?,
    phone: Boolean,
    working: Boolean = false,
    role: String = crewRole(agent),
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        Modifier.fillMaxWidth().semantics { contentDescription = name },
        verticalArrangement = Arrangement.spacedBy(if (phone) PhoneReplyGap else ReplyStackGap),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mascot(agent = agent, size = 20.dp, working = working)
            BasicText(
                text = name,
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold, color = Nv.text),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Box(
                Modifier
                    .clip(RolePillShape)
                    .background(Nv.surface2, RolePillShape)
                    .padding(horizontal = 6.dp, vertical = 1.dp),
            ) {
                BasicText(
                    text = role,
                    style = NvType.meta.copy(fontSize = 10.5.sp, fontWeight = FontWeight.Medium, color = Nv.text2),
                    maxLines = 1,
                )
            }
            Spacer(Modifier.weight(1f))
            if (meta != null) {
                BasicText(
                    text = meta,
                    style = NvType.meta.tabular().copy(fontSize = 11.5.sp, color = Nv.text3),
                    maxLines = 1,
                )
            }
        }
        content()
    }
}

@Composable
private fun V4UserBubble(
    text: String,
    failed: Boolean,
    lifted: Boolean,
    phone: Boolean,
    modifier: Modifier = Modifier,
) {
    val shape = if (phone) PhoneBubbleShape else NvShapes.lg
    val borderColor = when {
        failed -> Nv.danger.copy(alpha = 0.45f)
        lifted -> Nv.borderStrong
        else -> Nv.border
    }
    val textStyle = if (phone) {
        NvType.body.copy(fontSize = 16.sp, lineHeight = 23.sp, color = Nv.text)
    } else {
        NvType.body.copy(color = Nv.text)
    }
    Box(
        modifier
            .then(if (phone) Modifier.testTag(PHONE_BUBBLE_TAG).widthIn(max = PhoneBubbleMax) else Modifier.widthIn(max = DeskBubbleMax))
            .nvCardSurface(shape = shape, fill = Nv.surface2, borderColor = borderColor, showSpecular = true)
            .padding(horizontal = 15.dp, vertical = 11.dp),
    ) {
        BasicText(text = text, style = textStyle)
    }
}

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
    val copier = rememberCopier()
    val iconTouch = if (NomiTheme.coarsePointer) SmallIconTouchCoarse else SmallIconTouchDesk

    Column(
        Modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.End,
        verticalArrangement = Arrangement.spacedBy(UserStackGap),
    ) {
        if (split.files.isNotEmpty()) MessageAttachments(split.files, phone = phone)
        if (split.text.isNotEmpty()) {
            if (phone) {
                Column(
                    horizontalAlignment = Alignment.End,
                    verticalArrangement = Arrangement.spacedBy(UserStackGap),
                ) {
                    Box(
                        Modifier
                            .alpha(if (lifted) LIFTED_ALPHA else SHOWN_ALPHA)
                            .pointerInput(onMore) { detectTapGestures(onLongPress = { onMore() }) }
                            .semantics { onLongClick(MORE_LABEL) { onMore(); true } },
                    ) {
                        V4UserBubble(split.text, failed = failed, lifted = false, phone = true)
                    }
                    if (failed) FailedFilesNote(onRetry, onDiscard)
                }
            } else {
                V4UserBubble(
                    text = split.text,
                    failed = failed,
                    lifted = false,
                    phone = false,
                    modifier = Modifier.alpha(if (failed || sending) UNSENT_ALPHA else SHOWN_ALPHA),
                )
            }
        } else if (failed) {
            FailedFilesNote(onRetry, onDiscard)
        }

        if (!phone) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(NoteGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                when {
                    sending -> {
                        DsSpinner(NoteGlyph, Nv.text3)
                        BasicText(SENDING, style = NvType.meta.copy(color = Nv.text3))
                    }
                    failed -> if (split.text.isNotEmpty()) {
                        FailedFilesNote(onRetry, onDiscard)
                    }
                    else -> {
                        if (split.text.isNotEmpty()) {
                            Box(
                                Modifier
                                    .size(iconTouch)
                                    .clip(NvShapes.xs)
                                    .clickable(role = Role.Button) { copier.copy(split.text) }
                                    .semantics { contentDescription = if (copier.copied) "Copied" else "Copy message" },
                                contentAlignment = Alignment.Center,
                            ) {
                                CopyGlyph(copier.copied, 13.dp, if (copier.copied) Nv.accentText else Nv.text3)
                            }
                        }
                        Box(
                            Modifier
                                .size(iconTouch)
                                .clip(NvShapes.xs)
                                .clickable(role = Role.Button, onClick = onDelete)
                                .semantics { contentDescription = "Delete message" },
                            contentAlignment = Alignment.Center,
                        ) {
                            DsIcon(Lucide.Trash, 13.dp, Nv.text3)
                        }
                        BasicText(
                            text = time,
                            style = NvType.meta.tabular().copy(fontSize = 11.sp, color = Nv.text3),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun FailedFilesNote(onRetry: () -> Unit, onDiscard: () -> Unit) {
    Row(
        Modifier.heightIn(min = if (NomiTheme.coarsePointer) 36.dp else 28.dp),
        horizontalArrangement = Arrangement.spacedBy(NoteGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.Alert, NoteGlyph, Nv.danger)
        BasicText(NOT_SENT, style = NvType.meta.copy(color = Nv.danger))
        NvButton(
            label = RETRY,
            onClick = onRetry,
            variant = NvButtonVariant.Ghost,
            size = NvButtonSize.Sm,
        )
        NvButton(
            label = DISCARD,
            onClick = onDiscard,
            variant = NvButtonVariant.Danger,
            size = NvButtonSize.Sm,
        )
    }
}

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
    val steps = remember(message.stepsJson, entry.foldedSteps) { entry.foldedSteps + parseReplySteps(message.stepsJson) }
    val statusOnly = isStatusOnly(blocks)
    val author = message.agentDisplayName ?: message.agentType ?: FALLBACK_AGENT
    val name = message.agentDisplayName ?: message.agentType?.let(::agentName) ?: FALLBACK_AGENT
    val time = clock(message.createdAt, timeZone)
    V4AgentTurn(crewOf(message), name, meta = time, phone = phone, working = entry.thinkingOnly && working) {
        ActivityDisclosure(entry.thinking, steps, live = entry.thinkingOnly && working)
        if (entry.thinkingOnly) return@V4AgentTurn
        if (blocks.isEmpty()) {
            val (cleanText, inlineSuggestions) = splitInlineSuggestions(message.content, streaming = false)
            if (cleanText.isNotBlank()) {
                Prose(cleanText, phone = phone)
            }
            if (row.latest && !working && inlineSuggestions.isNotEmpty()) {
                ai.nomi.feature.chat.blocks.FollowUpsBlock(
                    ai.nomi.feature.chat.views.ChatView.Suggestions(title = null, items = inlineSuggestions),
                    answered = row.answered,
                    onSend = onSendAnswer,
                )
            }
        } else {
            MessageBlocks(
                blocks, author, message.content, approval, onResolveApproval,
                answered = row.answered, onSend = onSendAnswer, timeZone = timeZone, phone = phone,
            )
        }
        if (statusOnly) return@V4AgentTurn
        val rated = when (message.myFeedback) {
            RATING_UP -> ReplyFeedback.Liked
            RATING_DOWN -> ReplyFeedback.Disliked
            else -> null
        }
        if (phone) {
            Column(verticalArrangement = Arrangement.spacedBy(ReplyStackGap)) {
                V4PhoneReplyActionBar(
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
            V4ReplyActionBar(
                text = message.content,
                onFeedback = { value ->
                    replies.rate(message.id, when (value) { ReplyFeedback.Liked -> RATING_UP; ReplyFeedback.Disliked -> RATING_DOWN; null -> null })
                    true
                },
                onDislike = { dislike ->
                    replies.sendDislike(message.id, dislike)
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

private fun RegenerateChoice.Style.toFeature() = RegenerateStyle.entries[ordinal]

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
        lifted = if (mine != null && mineText.isNotEmpty()) ({ V4UserBubble(mineText, failed = mine.failed, lifted = true, phone = true) }) else null,
    ) {
        if (mine != null) {
            SheetRow(Lucide.Copy, MINE_COPY, { clipboard.setText(AnnotatedString(mineText)); close() })
            if (mine.failed) SheetRow(Lucide.Trash, DISCARD, { onDiscardSend(mine.message.id); close() }, danger = true)
        }
    }
}

private fun dayOf(epochMs: Long, timeZone: TimeZone): LocalDate = Instant.fromEpochMilliseconds(epochMs).toLocalDateTime(timeZone).date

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

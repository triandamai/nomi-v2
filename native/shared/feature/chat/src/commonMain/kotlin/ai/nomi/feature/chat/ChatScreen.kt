package ai.nomi.feature.chat

import ai.nomi.data.ChatState
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.chat.JumpToLatest
import ai.nomi.designsystem.ds.thread.ChatComposer
import ai.nomi.designsystem.ds.thread.ChatTopBar
import ai.nomi.designsystem.ds.thread.PhoneChatNavBar
import ai.nomi.designsystem.ds.thread.PhoneComposer
import ai.nomi.designsystem.ds.thread.PhoneStarters
import ai.nomi.designsystem.ds.thread.Starter
import ai.nomi.designsystem.ds.thread.Starters
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.launch
import kotlinx.datetime.TimeZone

const val CHAT_SCREEN_TAG = "chat-screen"

private const val NO_ITEMS = 0
private const val LAST_OFFSET = 1
/** Scrolled to the last row's end, not its top: a long reply ends in its reply bar. */
private const val TO_ITS_END = Int.MAX_VALUE
private const val UNTITLED = "New chat"
/** `mobile_message`: what the composer asks on a phone. */
private const val PLACEHOLDER = "Message Nomi"
/** `chat_placeholder`: what it asks on a desktop. */
private const val DESK_PLACEHOLDER = "Ask anything…"
private const val BACK_LABEL = "Back"
private const val LOADING = "Loading messages"

/** Below this width (or on a finger) the chat is the phone's (`phone` in `ChatView.svelte`). */
private val PhoneBreakpoint = 768.dp
/** `lg:` — the desktop's roomier padding. */
private val WideBreakpoint = 1024.dp
/** `max-w-180`: the conversation reads in a 720 column. */
internal val ColumnMaxWidth = 720.dp
private val PhonePadX = 16.dp
private val PhonePadTop = 16.dp
private val PhonePadBottom = 20.dp
private val DeskPadX = 16.dp
private val DeskPadTop = 24.dp
private val WidePadX = 48.dp
private val WidePadTop = 40.dp
private val DeskPadBottom = 32.dp
private val DeskDockBottom = 16.dp
private val WideDockBottom = 24.dp
private val DockGap = 8.dp
private val JumpLift = 12.dp
private val TopBarPadY = 10.dp
private val TopBarGap = 4.dp
private val LoadingSize = 20.dp

/** The blank chat's starters (`STARTERS`, App / Home → Suggestions Ce004), each to who owns it. */
private val DeskStarters = listOf(
    Crew.Dana to "Summarize this week’s spending",
    Crew.Rena to "Plan my Saturday",
    Crew.Koda to "Start a small website project",
    Crew.Kala to "Remind me to stretch at 4pm",
)

/** A phone's New chat (`PHONE_STARTERS`, kEp8c): the pen's own four. */
private val PhoneStarterList = listOf(
    Crew.Koda to "Build a menu page for my warung",
    Crew.Maya to "Turn a photo of my price list into an order form",
    Crew.Nomi to "What can I build in 10 minutes?",
    Crew.Rena to "Remind me to check pre-orders at 4pm",
)

/**
 * Hands text to the platform's share sheet; null where there is none, and a shared link goes to the clipboard
 * instead.
 */
val LocalShareText = staticCompositionLocalOf<((String) -> Unit)?> { null }

/** [onBack] adds a back action for shells without a system back gesture (desktop); null hides it. */
@Composable
fun ChatScreen(
    viewModel: ChatViewModel,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    /** Inside a project's workspace, whose own bar names it: no app bar, and the composer asks for project work. */
    embedded: Boolean = false,
    placeholder: String = PLACEHOLDER,
) {
    val chat by viewModel.chat.collectAsStateWithLifecycle()
    val composer by viewModel.composer.collectAsStateWithLifecycle()
    val title by viewModel.title.collectAsStateWithLifecycle()
    val approvals by viewModel.approvals.collectAsStateWithLifecycle()
    val feedback by viewModel.feedback.collectAsStateWithLifecycle()
    val shareText = LocalShareText.current
    val clipboard = LocalClipboardManager.current
    val replies = remember(viewModel, shareText) {
        ReplyHandlers(
            rate = viewModel::rate,
            sendDislike = viewModel::sendDislike,
            closeDislike = viewModel::closeDislike,
            delete = viewModel::deleteReply,
            regenerate = viewModel::regenerate,
            share = { messageId, done ->
                viewModel.shareReply(messageId) { link ->
                    if (link != null) {
                        if (shareText != null) shareText(link) else clipboard.setText(AnnotatedString(link))
                    }
                    done(link != null)
                }
            },
        )
    }
    LifecycleResumeEffect(viewModel) {
        viewModel.onVisible()
        onPauseOrDispose { viewModel.onHidden() }
    }
    ChatContent(
        title = title,
        chat = chat,
        composer = composer,
        onDraftChange = viewModel::onDraftChange,
        onSend = viewModel::send,
        onSuggestion = viewModel::useSuggestion,
        onBack = onBack,
        modifier = modifier,
        approvals = approvals,
        onResolveApproval = viewModel::resolveApproval,
        onSendAnswer = viewModel::sendAnswer,
        onRetrySend = viewModel::retrySend,
        onDiscardSend = viewModel::discardSend,
        showAppBar = !embedded,
        placeholder = placeholder,
        feedback = feedback,
        replies = replies,
    )
}

/**
 * One chat, as `ChatView.svelte` draws it. On a phone (a finger, or narrower than 768): the nav bar, the thread's
 * bubbles and replies, then the phone's composer. On a desktop: the top bar, the thread in a 720 column, the composer.
 */
@Composable
fun ChatContent(
    title: String,
    chat: ChatState?,
    composer: ChatComposerState,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onSuggestion: (String) -> Unit,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
    timeZone: TimeZone = TimeZone.currentSystemDefault(),
    approvals: Map<String, ApprovalState> = emptyMap(),
    onResolveApproval: (messageId: String, approve: Boolean, remember: Boolean) -> Unit = { _, _, _ -> },
    /** Sends what a view answered for the person (a suggestion, decision, form…); null leaves views read-only. */
    onSendAnswer: ((String) -> Unit)? = null,
    /** Sends a message that wasn't sent again, by its id. */
    onRetrySend: (String) -> Unit = {},
    /** Drops a message that wasn't sent, by its id. */
    onDiscardSend: (String) -> Unit = {},
    showAppBar: Boolean = true,
    placeholder: String = PLACEHOLDER,
    /** Each reply's feedback beyond its stored rating, by message id. */
    feedback: Map<String, ReplyFeedbackState> = emptyMap(),
    replies: ReplyHandlers = ReplyHandlers(),
) {
    val latestFeedback = rememberUpdatedState(feedback)
    BoxWithConstraints(modifier.fillMaxSize().background(Ds.bg).testTag(CHAT_SCREEN_TAG)) {
        val phone = NomiTheme.coarsePointer || maxWidth < PhoneBreakpoint
        val wide = !phone && maxWidth >= WideBreakpoint
        val shownTitle = title.ifBlank { UNTITLED }
        Column(Modifier.fillMaxSize().safeDrawingPadding().imePadding()) {
            if (showAppBar) {
                if (phone) PhoneChatNavBar(shownTitle, onBack = onBack) else DeskTopBar(shownTitle, onBack, if (wide) WidePadX else DeskPadX)
            }
            val pad = when {
                phone -> PaddingValues(start = PhonePadX, end = PhonePadX, top = PhonePadTop, bottom = PhonePadBottom)
                wide -> PaddingValues(start = WidePadX, end = WidePadX, top = WidePadTop, bottom = DeskPadBottom)
                else -> PaddingValues(start = DeskPadX, end = DeskPadX, top = DeskPadTop, bottom = DeskPadBottom)
            }
            Box(Modifier.weight(1f).fillMaxWidth()) {
                when {
                    chat == null -> DsSpinner(LoadingSize, Ds.text3, Modifier.align(Alignment.Center).semantics { contentDescription = LOADING })
                    chat.messages.isEmpty() && chat.draft == null && chat.activeAgent == null ->
                        EmptyThread(phone, onSuggestion, Modifier.padding(pad).align(if (phone) Alignment.BottomCenter else Alignment.Center))
                    else -> Thread(
                        chat, phone, pad, timeZone, approvals, onResolveApproval, onSendAnswer, onRetrySend, onDiscardSend,
                        feedback, { id -> awaitDislike(latestFeedback, id) }, replies,
                    )
                }
            }
            val notices = listOfNotNull(
                chat?.lastError?.let { "Something went wrong — try sending again." },
                if (chat?.accessLost == true) "This chat is no longer available." else null,
                composer.error,
            )
            if (phone) {
                notices.forEach { ErrorCallout(it, Modifier.padding(horizontal = PhonePadX).padding(bottom = DockGap)) }
                PhoneComposer(
                    value = composer.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = placeholder,
                    waiting = composer.sending,
                )
            } else {
                Column(
                    Modifier
                        .align(Alignment.CenterHorizontally)
                        .padding(horizontal = if (wide) WidePadX else DeskPadX)
                        .padding(bottom = if (wide) WideDockBottom else DeskDockBottom)
                        .widthIn(max = ColumnMaxWidth)
                        .fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(DockGap),
                ) {
                    notices.forEach { ErrorCallout(it) }
                    ChatComposer(
                        value = composer.draft,
                        onValueChange = onDraftChange,
                        onSend = onSend,
                        placeholder = if (placeholder == PLACEHOLDER) DESK_PLACEHOLDER else placeholder,
                        waiting = composer.sending,
                        pickerAbove = true,
                    )
                }
            }
        }
    }
}

/** The desktop's bar over the chat: back where the shell has no back of its own, then the chat's [ChatTopBar]. */
@Composable
private fun DeskTopBar(title: String, onBack: (() -> Unit)?, padX: Dp) {
    Column(Modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = padX, vertical = TopBarPadY),
            horizontalArrangement = Arrangement.spacedBy(TopBarGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (onBack != null) DsIconButton(Lucide.ChevronLeft, BACK_LABEL, onBack, variant = DsIconButtonVariant.Ghost)
            // Rename, pin, move and the chat's menu wait for data native doesn't have yet: left out, not drawn dead.
            ChatTopBar(title, Modifier.weight(1f))
        }
        DsRule()
    }
}

/** A blank chat: the starters, each asked of who owns it (an @mention), put in the composer to send. */
@Composable
private fun EmptyThread(phone: Boolean, onSuggestion: (String) -> Unit, modifier: Modifier) {
    val list = if (phone) PhoneStarterList else DeskStarters
    val items = list.map { (crew, label) -> Starter(crew, label, "→ ${crew.name.lowercase()}") }
    val pick = { index: Int -> list[index].let { (crew, label) -> onSuggestion(withMention(label, crew)) } }
    Box(modifier.widthIn(max = ColumnMaxWidth).fillMaxWidth()) {
        if (phone) PhoneStarters(items, pick) else Starters(items, pick)
    }
}

/** `withMention`: a starter asked of its owner ("@Dana …"); Nomi's are asked as they are. */
private fun withMention(text: String, crew: Crew): String =
    if (crew == Crew.Nomi || text.trimStart().lowercase().startsWith("@${crew.displayName.lowercase()}")) text else "@${crew.displayName} $text"

/** The conversation: day dividers, each turn, the reply on its way, and Jump to latest once the reader scrolls back. */
@Composable
private fun Thread(
    chat: ChatState,
    phone: Boolean,
    pad: PaddingValues,
    timeZone: TimeZone,
    approvals: Map<String, ApprovalState>,
    onResolveApproval: (messageId: String, approve: Boolean, remember: Boolean) -> Unit,
    onSendAnswer: ((String) -> Unit)?,
    onRetrySend: (String) -> Unit,
    onDiscardSend: (String) -> Unit,
    feedback: Map<String, ReplyFeedbackState>,
    dislikeSettled: suspend (String) -> Boolean,
    replies: ReplyHandlers,
) {
    val working = chat.activeAgent != null || chat.draft != null
    val rows = remember(chat.messages, chat.draft, chat.activeAgent, timeZone, phone) { threadRows(chat, timeZone, phone) }
    val list = rememberLazyListState()
    val count = rows.size
    val state = rememberThreadState()
    // Where the reader is: following the newest line, or scrolled back (then new replies wait behind Jump to latest).
    val atEnd by remember { derivedStateOf { !list.canScrollForward } }
    var unseen by remember { mutableIntStateOf(NO_ITEMS) }
    val scope = rememberCoroutineScope()
    // Follow the conversation: new messages and streaming text keep the newest line in view, unless the reader
    // scrolled back to read; then what arrives is counted on the jump button instead.
    LaunchedEffect(count, chat.draft?.text?.length) {
        if (count <= NO_ITEMS) return@LaunchedEffect
        if (atEnd || list.firstVisibleItemIndex == NO_ITEMS) list.animateScrollToItem(count - LAST_OFFSET, TO_ITS_END) else unseen++
    }
    LaunchedEffect(atEnd) { if (atEnd) unseen = NO_ITEMS }
    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = list,
            modifier = Modifier.fillMaxSize(),
            contentPadding = pad,
            verticalArrangement = Arrangement.spacedBy(if (phone) PhoneTurnGap else DeskTurnGap, if (phone) Alignment.Bottom else Alignment.Top),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            itemsIndexed(rows, key = { _, row -> row.key }) { _, row ->
                Box(
                    Modifier
                        .animateItem(fadeInSpec = DsMotion.effects(), placementSpec = DsMotion.spatial(), fadeOutSpec = DsMotion.fast())
                        .widthIn(max = ColumnMaxWidth)
                        .fillMaxWidth(),
                ) {
                    ThreadRowView(
                        row, phone, working, timeZone, approvals, onResolveApproval, onSendAnswer, onRetrySend, onDiscardSend,
                        feedback, dislikeSettled, replies, state,
                    )
                }
            }
        }
        // Back to the bottom when the reader has scrolled up, with how many replies came in meanwhile.
        AnimatedVisibility(
            visible = !atEnd && count > NO_ITEMS,
            modifier = Modifier.align(Alignment.BottomCenter).padding(bottom = JumpLift),
            enter = slideInVertically(DsMotion.spatial()) { it } + fadeIn(DsMotion.effects()),
            exit = slideOutVertically(DsMotion.fast()) { it } + fadeOut(DsMotion.fast()),
        ) {
            JumpToLatest(unseen, onClick = { scope.launch { list.animateScrollToItem(count - LAST_OFFSET, TO_ITS_END) } })
        }
    }
    ThreadOverlays(phone, state, replies)
}

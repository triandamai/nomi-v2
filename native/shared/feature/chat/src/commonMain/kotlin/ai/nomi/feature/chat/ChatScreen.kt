package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.mobile.isPhoneLayout

import ai.nomi.data.ChatState
import ai.nomi.designsystem.ds.ComposerAgent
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
import ai.nomi.feature.files.Blocked
import ai.nomi.feature.files.ComposerFiles
import ai.nomi.feature.files.UploadStatus
import ai.nomi.feature.files.blockedLine
import ai.nomi.feature.files.blockedReason
import ai.nomi.feature.files.rememberFilePicker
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
import androidx.compose.foundation.lazy.LazyListState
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
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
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
import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.i18n.untitledChat
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.chat_back
import ai.nomi.feature.chat.resources.chat_desk_placeholder
import ai.nomi.feature.chat.resources.chat_gone
import ai.nomi.feature.chat.resources.chat_loading
import ai.nomi.feature.chat.resources.chat_placeholder
import ai.nomi.feature.chat.resources.chat_thinking_suffix
import ai.nomi.feature.chat.resources.chat_went_wrong
import ai.nomi.feature.chat.resources.starter_order_form
import ai.nomi.feature.chat.resources.starter_preorders
import ai.nomi.feature.chat.resources.starter_saturday
import ai.nomi.feature.chat.resources.starter_spending
import ai.nomi.feature.chat.resources.starter_stretch
import ai.nomi.feature.chat.resources.starter_ten_minutes
import ai.nomi.feature.chat.resources.starter_warung_menu
import ai.nomi.feature.chat.resources.starter_website
import org.jetbrains.compose.resources.stringResource

const val CHAT_SCREEN_TAG = "chat-screen"

/** One share of the free space: `weight(FILL)`. */
internal const val FILL = 1f
private const val NO_ITEMS = 0
private const val USER_ROLE = "user"
/** `chat_nav_working`: "{name} · thinking". */
private const val LAST_OFFSET = 1
/** `mobile_message`: what the composer asks on a phone. */
/** `chat_placeholder`: what it asks on a desktop. */

/** `lg:` — the desktop's roomier padding. */
internal val WideBreakpoint = 1024.dp
/** `max-w-180`: the conversation reads in a 720 column. */
internal val ColumnMaxWidth = 720.dp
internal val PhonePadX = 16.dp
internal val PhonePadTop = 16.dp
internal val PhonePadBottom = 20.dp
internal val DeskPadX = 16.dp
internal val DeskPadTop = 24.dp
internal val WidePadX = 48.dp
internal val WidePadTop = 40.dp
internal val DeskPadBottom = 32.dp
/** A project's pane: `px-5 pt-5`. */
private val PanePad = 20.dp
internal val DeskDockBottom = 16.dp
internal val WideDockBottom = 24.dp
internal val DockGap = 8.dp
private val JumpLift = 12.dp
private val TopBarPadY = 10.dp
private val TopBarGap = 4.dp
private val LoadingSize = 20.dp

/** The blank chat's starters (`STARTERS`, App / Home → Suggestions Ce004), each to who owns it. */
internal val DeskStarters = listOf(
    Crew.Dana to Res.string.starter_spending,
    Crew.Rena to Res.string.starter_saturday,
    Crew.Koda to Res.string.starter_website,
    Crew.Kala to Res.string.starter_stretch,
)

/** A phone's New chat (`PHONE_STARTERS`, kEp8c): the pen's own four. */
internal val PhoneStarterList = listOf(
    Crew.Koda to Res.string.starter_warung_menu,
    Crew.Maya to Res.string.starter_order_form,
    Crew.Nomi to Res.string.starter_ten_minutes,
    Crew.Rena to Res.string.starter_preorders,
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
    /** The composer's prompt; null: the chat's own ("Message Nomi", "Ask anything…" on a desktop). */
    placeholder: String? = null,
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
    val picker = rememberFilePicker(viewModel::attach)
    val attach = picker.takeIf { viewModel.canAttach }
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
        onAttach = attach,
        onRetryFile = viewModel::retryFile,
        onRemoveFile = viewModel::removeFile,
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
    /** The composer's prompt; null: the chat's own ("Message Nomi", "Ask anything…" on a desktop). */
    placeholder: String? = null,
    /** Each reply's feedback beyond its stored rating, by message id. */
    feedback: Map<String, ReplyFeedbackState> = emptyMap(),
    replies: ReplyHandlers = ReplyHandlers(),
    /** Opens the system's file picker; null leaves Attach out. */
    onAttach: (() -> Unit)? = null,
    /** Uploads a failed file again, by its key. */
    onRetryFile: (String) -> Unit = {},
    /** Takes a file out of the composer, by its key. */
    onRemoveFile: (String) -> Unit = {},
) {
    val latestFeedback = rememberUpdatedState(feedback)
    BoxWithConstraints(modifier.fillMaxSize().background(Ds.bg).testTag(CHAT_SCREEN_TAG)) {
        // The phone's layout follows the window (and the pointer), as the web's does; the pane's own width only picks
        // the desktop's padding: a project's pane (`px-5 pt-5`), or the roomier `lg:` one in a wide pane.
        val phone = isPhoneLayout()
        val pane = !phone && !showAppBar
        val wide = !phone && !pane && maxWidth >= WideBreakpoint
        val shownTitle = title.ifBlank { untitledChat() }
        val loadingLabel = stringResource(Res.string.chat_loading)
        Column(Modifier.fillMaxSize().safeDrawingPadding().imePadding()) {
            if (showAppBar) {
                if (phone) PhoneChatNavBar(shownTitle, onBack = onBack, who = chat?.let { answering(it) }) else DeskTopBar(shownTitle, onBack, if (wide) WidePadX else DeskPadX)
            }
            val pad = when {
                phone -> PaddingValues(start = PhonePadX, end = PhonePadX, top = PhonePadTop, bottom = PhonePadBottom)
                pane -> PaddingValues(start = PanePad, end = PanePad, top = PanePad, bottom = DeskPadBottom)
                wide -> PaddingValues(start = WidePadX, end = WidePadX, top = WidePadTop, bottom = DeskPadBottom)
                else -> PaddingValues(start = DeskPadX, end = DeskPadX, top = DeskPadTop, bottom = DeskPadBottom)
            }
            Box(Modifier.weight(FILL).fillMaxWidth()) {
                when {
                    chat == null -> DsSpinner(LoadingSize, Ds.text3, Modifier.align(Alignment.Center).semantics { contentDescription = loadingLabel })
                    chat.messages.isEmpty() && chat.draft == null && chat.activeAgent == null ->
                        EmptyThread(phone, onSuggestion, Modifier.padding(pad).align(if (phone) Alignment.BottomCenter else Alignment.Center))
                    else -> Thread(
                        chat, phone, pad, timeZone, approvals, onResolveApproval, onSendAnswer, onRetrySend, onDiscardSend,
                        feedback, { id -> awaitDislike(latestFeedback, id) }, replies,
                    )
                }
            }
            val notices = listOfNotNull(
                chat?.lastError?.let { stringResource(Res.string.chat_went_wrong) },
                if (chat?.accessLost == true) stringResource(Res.string.chat_gone) else null,
                composer.error?.resolve(),
            )
            // Send waits while a file uploads; a failed or refused one keeps it off and the line says why.
            val blocked = blockedReason(composer.files)
            val waiting = composer.sending || blocked == Blocked.Uploading
            val attached = composer.files.any { it.status == UploadStatus.Ready }
            val files: (@Composable () -> Unit)? = if (composer.files.isEmpty() && composer.filesNote == null) null else {
                { ComposerFiles(composer.files, composer.filesNote?.resolve(), phone, onRetryFile, onRemoveFile) }
            }
            if (phone) {
                notices.forEach { ErrorCallout(it, Modifier.padding(horizontal = PhonePadX).padding(bottom = DockGap)) }
                PhoneComposer(
                    value = composer.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = placeholder ?: stringResource(Res.string.chat_placeholder),
                    waiting = waiting,
                    onAttach = onAttach,
                    files = files,
                    attached = attached,
                    blocked = blockedLine(blocked)?.resolve(),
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
                        placeholder = placeholder ?: stringResource(Res.string.chat_desk_placeholder),
                        waiting = waiting,
                        pickerAbove = true,
                        onAttach = onAttach,
                        files = files,
                        attached = attached,
                        blocked = blockedLine(blocked)?.resolve(),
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
            if (onBack != null) DsIconButton(Lucide.ChevronLeft, stringResource(Res.string.chat_back), onBack, variant = DsIconButtonVariant.Ghost)
            // Rename, pin, move and the chat's menu wait for data native doesn't have yet: left out, not drawn dead.
            ChatTopBar(title, Modifier.weight(FILL))
        }
        DsRule()
    }
}

/** A blank chat: the starters, each asked of who owns it (an @mention), put in the composer to send. */
@Composable
private fun EmptyThread(phone: Boolean, onSuggestion: (String) -> Unit, modifier: Modifier) {
    val list = if (phone) PhoneStarterList else DeskStarters
    val labels = list.map { stringResource(it.second) }
    val items = list.mapIndexed { i, (crew, _) -> Starter(crew, labels[i], "→ ${crew.name.lowercase()}") }
    val pick = { index: Int -> onSuggestion(withMention(labels[index], list[index].first)) }
    Box(modifier.widthIn(max = ColumnMaxWidth).fillMaxWidth()) {
        if (phone) PhoneStarters(items, pick) else Starters(items, pick)
    }
}

/** `withMention`: a starter asked of its owner ("@Dana …"); Nomi's are asked as they are. */
internal fun withMention(text: String, crew: Crew): String =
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
    // Only a new row is a new reply: the words of one already streaming in keep it followed but are not counted again.
    var counted by remember { mutableIntStateOf(count) }
    LaunchedEffect(count, chat.draft?.text?.length) {
        val added = count != counted
        counted = count
        if (count <= NO_ITEMS) return@LaunchedEffect
        if (atEnd || list.firstVisibleItemIndex == NO_ITEMS) list.followToEnd(count - LAST_OFFSET) else if (added) unseen++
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
            JumpToLatest(unseen, onClick = { scope.launch { list.followToEnd(count - LAST_OFFSET) } })
        }
    }
    ThreadOverlays(phone, state, replies, onDiscardSend, dislikeSettled)
}

/** Past any row's height: snapping to it lands on the row's end, which the list then clamps to the content's end. */
private const val ROW_END = Int.MAX_VALUE

/**
 * Follows the thread down to [last]'s end, not its top, so a long reply ends on its reply bar. Off screen, the row is
 * scrolled to first; then the list snaps to its end. Nothing is added to an offset, so a row already on screen is never
 * scrolled back.
 */
internal suspend fun LazyListState.followToEnd(last: Int) {
    if (layoutInfo.visibleItemsInfo.none { it.index == last }) animateScrollToItem(last)
    scrollToItem(last, ROW_END)
}

/**
 * Who answers in the chat, under the phone's title (`answering` in `ChatView.svelte`): whoever is at it ("Koda is
 * working…"), else the last of the crew to reply, else Nomi.
 */
@Composable
private fun answering(chat: ChatState): ComposerAgent {
    chat.activeAgent?.let { active ->
        val crew = Crew.forAgentType(active.agentType)
        return ComposerAgent(crew, stringResource(Res.string.chat_thinking_suffix, crew.displayName))
    }
    val last = chat.messages.lastOrNull { it.role != USER_ROLE && it.agentDisplayName != null } ?: return ComposerAgent(Crew.Nomi, Crew.Nomi.displayName)
    return ComposerAgent(crewOf(last), last.agentDisplayName ?: Crew.Nomi.displayName)
}

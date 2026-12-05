package ai.nomi.feature.chat

import androidx.compose.animation.togetherWith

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
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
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

const val CHAT_SCREEN_TAG = "chat-screen"

/** One share of the free space: `weight(FILL)`. */
internal const val FILL = 1f
private const val NO_ITEMS = 0
private const val USER_ROLE = "user"
/** `chat_nav_working`: "{name} · thinking". */
private const val WORKING_SUFFIX = " · thinking"
private const val UNTITLED = "New chat"
/** `mobile_message`: what the composer asks on a phone. */
internal const val PLACEHOLDER = "Message Nomi"
/** `chat_placeholder`: what it asks on a desktop. */
internal const val DESK_PLACEHOLDER = "Ask anything…"
private const val BACK_LABEL = "Back"
private const val LOADING = "Loading messages"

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
    Crew.Dana to "Summarize this week’s spending",
    Crew.Rena to "Plan my Saturday",
    Crew.Koda to "Start a small website project",
    Crew.Kala to "Remind me to stretch at 4pm",
)

/** A phone's New chat (`PHONE_STARTERS`, kEp8c): the pen's own four. */
internal val PhoneStarterList = listOf(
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
        onSelectModel = viewModel::selectModel,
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
    /** Opens the system's file picker; null leaves Attach out. */
    onAttach: (() -> Unit)? = null,
    /** Uploads a failed file again, by its key. */
    onRetryFile: (String) -> Unit = {},
    /** Takes a file out of the composer, by its key. */
    onRemoveFile: (String) -> Unit = {},
    onSelectModel: ((String) -> Unit)? = null,
) {
    val latestFeedback = rememberUpdatedState(feedback)
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    var composerFocused by remember { mutableStateOf(false) }
    val dismissKeyboard = remember(focusManager, keyboard) {
        {
            keyboard?.hide()
            focusManager.clearFocus()
        }
    }
    BoxWithConstraints(modifier.fillMaxSize().background(Ds.bg).testTag(CHAT_SCREEN_TAG)) {
        // The phone's layout follows the window (and the pointer), as the web's does; the pane's own width only picks
        // the desktop's padding: a project's pane (`px-5 pt-5`), or the roomier `lg:` one in a wide pane.
        val phone = isPhoneLayout()
        val dismissOnTap = phone || NomiTheme.coarsePointer
        val tapToDismiss = Modifier.dismissKeyboardOnTap(dismissOnTap, { composerFocused }, dismissKeyboard)
        val pane = !phone && !showAppBar
        val wide = !phone && !pane && maxWidth >= WideBreakpoint
        val shownTitle = title.ifBlank { UNTITLED }
        Column(Modifier.fillMaxSize().safeDrawingPadding().imePadding()) {
            if (showAppBar) {
                Box(tapToDismiss) {
                    if (phone) PhoneChatNavBar(shownTitle, onBack = onBack, who = chat?.let(::answering)) else DeskTopBar(shownTitle, onBack, if (wide) WidePadX else DeskPadX)
                }
            }
            val pad = when {
                phone -> PaddingValues(start = PhonePadX, end = PhonePadX, top = PhonePadTop, bottom = PhonePadBottom)
                pane -> PaddingValues(start = PanePad, end = PanePad, top = PanePad, bottom = DeskPadBottom)
                wide -> PaddingValues(start = WidePadX, end = WidePadX, top = WidePadTop, bottom = DeskPadBottom)
                else -> PaddingValues(start = DeskPadX, end = DeskPadX, top = DeskPadTop, bottom = DeskPadBottom)
            }
            Box(Modifier.weight(FILL).fillMaxWidth().then(tapToDismiss)) {
                val threadStage = when {
                    chat == null -> 0
                    chat.messages.isEmpty() && chat.draft == null && chat.activeAgent == null -> 1
                    else -> 2
                }
                val enter = androidx.compose.animation.fadeIn(DsMotion.effects())
                val exit = androidx.compose.animation.fadeOut(DsMotion.fast())
                androidx.compose.animation.AnimatedContent(
                    targetState = threadStage,
                    transitionSpec = { enter togetherWith exit },
                    label = "chat-thread-stage",
                ) { stage ->
                    Box(Modifier.fillMaxSize()) {
                        when (stage) {
                            0 -> ai.nomi.designsystem.ds.ChatThreadShimmer(
                                label = LOADING,
                                modifier = Modifier.align(Alignment.TopCenter),
                            )
                            1 -> EmptyThread(phone, onSuggestion, Modifier.padding(pad).align(if (phone) Alignment.BottomCenter else Alignment.Center))
                            else -> if (chat != null) {
                                Thread(
                                    chat, phone, pad, timeZone, approvals, onResolveApproval, onSendAnswer, onRetrySend, onDiscardSend,
                                    feedback, { id -> awaitDislike(latestFeedback, id) }, replies,
                                )
                            }
                        }
                    }
                }
            }
            val notices = listOfNotNull(
                chat?.lastError?.let { "Something went wrong" },
                if (chat?.accessLost == true) "This chat isn’t here" else null,
                composer.error,
            )
            // Send waits while a file uploads; a failed or refused one keeps it off and the line says why.
            val blocked = blockedReason(composer.files)
            val waiting = composer.sending || blocked == Blocked.Uploading
            val attached = composer.files.any { it.status == UploadStatus.Ready }
            val files: (@Composable () -> Unit)? = if (composer.files.isEmpty() && composer.filesNote == null) null else {
                { ComposerFiles(composer.files, composer.filesNote, phone, onRetryFile, onRemoveFile) }
            }
            val modelSheetOpen = remember { androidx.compose.runtime.mutableStateOf(false) }
            val canPickModel = composer.models.isNotEmpty() && onSelectModel != null
            val trackComposerFocus = Modifier.onFocusChanged { composerFocused = it.hasFocus }
            if (phone) {
                notices.forEach { ErrorCallout(it, Modifier.padding(horizontal = PhonePadX).padding(bottom = DockGap)) }
                PhoneComposer(
                    value = composer.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = placeholder,
                    modifier = trackComposerFocus,
                    model = composer.modelLabel,
                    onModel = if (canPickModel) ({ modelSheetOpen.value = true }) else null,
                    waiting = waiting,
                    onAttach = onAttach,
                    files = files,
                    attached = attached,
                    blocked = blockedLine(blocked),
                )
                if (canPickModel) {
                    ai.nomi.designsystem.ds.thread.PhoneModelSheet(
                        open = modelSheetOpen.value,
                        groups = composer.models,
                        onPick = { onSelectModel?.invoke(it) },
                        onClose = { modelSheetOpen.value = false },
                    )
                }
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
                        modifier = trackComposerFocus,
                        model = composer.modelLabel,
                        models = composer.models,
                        onPickModel = onSelectModel,
                        waiting = waiting,
                        pickerAbove = true,
                        onAttach = onAttach,
                        files = files,
                        attached = attached,
                        blocked = blockedLine(blocked),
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
            ChatTopBar(title, Modifier.weight(FILL))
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
    val reversedRows = remember(rows) { rows.asReversed() }
    val list = rememberLazyListState()
    val count = rows.size
    val state = rememberThreadState()
    // With reverseLayout = true, index 0 is the latest message at the bottom, so canScrollBackward means scrolled up.
    val atEnd by remember { derivedStateOf { !list.canScrollBackward } }
    val scope = rememberCoroutineScope()
    val lastRowKey = rows.lastOrNull()?.key
    val lastMessage = chat.messages.lastOrNull()
    // Initial open already starts at index 0 (the bottom); follow new activity back to index 0 when scrolled up
    // or when a new row shifts the anchor upward.
    LaunchedEffect(count, lastRowKey, chat.messages.size, lastMessage?.id, lastMessage?.content?.length, chat.draft?.text?.length, chat.activeAgent) {
        if (count > NO_ITEMS && list.canScrollBackward) list.scrollToLatest()
    }
    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = list,
            modifier = Modifier.fillMaxSize(),
            contentPadding = pad,
            reverseLayout = true,
            // In reverseLayout, Alignment.Top anchors short threads to the bottom (phone) and Alignment.Bottom to the top (desktop).
            verticalArrangement = Arrangement.spacedBy(if (phone) PhoneTurnGap else DeskTurnGap, if (phone) Alignment.Top else Alignment.Bottom),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            itemsIndexed(reversedRows, key = { _, row -> row.key }) { _, row ->
                val ephemeral = row is ThreadRow.Streaming || row is ThreadRow.Working
                Box(
                    Modifier
                        .animateItem(
                            fadeInSpec = if (ephemeral) null else DsMotion.effects(),
                            placementSpec = DsMotion.spatial(),
                            fadeOutSpec = if (ephemeral) null else DsMotion.fast(),
                        )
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
        // Back to the bottom when the reader has scrolled up.
        AnimatedVisibility(
            visible = !atEnd && count > NO_ITEMS,
            modifier = Modifier.align(Alignment.BottomCenter).padding(bottom = JumpLift),
            enter = slideInVertically(DsMotion.spatial()) { it } + fadeIn(DsMotion.effects()),
            exit = slideOutVertically(DsMotion.fast()) { it } + fadeOut(DsMotion.fast()),
        ) {
            JumpToLatest(NO_ITEMS, onClick = { scope.launch { list.scrollToLatest() } })
        }
    }
    ThreadOverlays(phone, state, replies, onDiscardSend, dislikeSettled)
}

/**
 * Returns a `reverseLayout = true` thread to index 0 (the bottom of the latest row). Off screen, the row is scrolled
 * to first; then the list snaps to offset 0 so the row's end sits at the bottom of the viewport.
 */
internal suspend fun LazyListState.scrollToLatest() {
    if (layoutInfo.visibleItemsInfo.none { it.index == NO_ITEMS }) animateScrollToItem(NO_ITEMS)
    scrollToItem(NO_ITEMS, NO_ITEMS)
}

/**
 * Who answers in the chat, under the phone's title (`answering` in `ChatView.svelte`): whoever is at it ("Koda is
 * working…"), else the last of the crew to reply, else Nomi.
 */
private fun answering(chat: ChatState): ComposerAgent {
    chat.activeAgent?.let { active ->
        val crew = Crew.forAgentType(active.agentType)
        return ComposerAgent(crew, "${crew.displayName}$WORKING_SUFFIX")
    }
    val last = chat.messages.lastOrNull { it.role != USER_ROLE && it.agentDisplayName != null } ?: return ComposerAgent(Crew.Nomi, Crew.Nomi.displayName)
    return ComposerAgent(crewOf(last), last.agentDisplayName ?: Crew.Nomi.displayName)
}

internal fun Modifier.dismissKeyboardOnTap(
    enabled: Boolean,
    isComposerFocused: () -> Boolean,
    onDismiss: () -> Unit,
): Modifier = if (!enabled) this else pointerInput(onDismiss) {
    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
        val slop = viewConfiguration.touchSlop
        var moved = false
        while (true) {
            val event = awaitPointerEvent(PointerEventPass.Final)
            val change = event.changes.firstOrNull { it.id == down.id } ?: break
            if ((change.position - down.position).getDistance() > slop) moved = true
            if (!change.pressed) {
                if (!moved && isComposerFocused()) onDismiss()
                break
            }
        }
    }
}

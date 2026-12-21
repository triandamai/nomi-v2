package ai.nomi.feature.chat

import ai.nomi.data.ChatState
import ai.nomi.designsystem.ds.ChatThreadShimmer
import ai.nomi.designsystem.ds.ComposerAgent
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.chat.JumpToLatest
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.thread.ModelMenuGroup
import ai.nomi.designsystem.ds.thread.PhoneChatNavBar
import ai.nomi.designsystem.ds.thread.PhoneComposer
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvComposerFrame
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvModelOption
import ai.nomi.designsystem.v4.NvModelPickerContent
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStarterChip
import ai.nomi.designsystem.v4.NvStarterChips
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import ai.nomi.feature.files.Blocked
import ai.nomi.feature.files.ComposerFiles
import ai.nomi.feature.files.UploadStatus
import ai.nomi.feature.files.blockedLine
import ai.nomi.feature.files.blockedReason
import ai.nomi.feature.files.rememberFilePicker
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.launch
import kotlinx.datetime.TimeZone

const val CHAT_SCREEN_TAG = "chat-screen"

internal const val FILL = 1f
private const val NO_ITEMS = 0
private const val USER_ROLE = "user"
private const val WORKING_SUFFIX = " · thinking"
private const val UNTITLED = "New chat"
internal const val PLACEHOLDER = "Message Nomi"
internal const val DESK_PLACEHOLDER = "Ask anything…"
private const val BACK_LABEL = "Back"
private const val LOADING = "Loading messages"
private const val ATTACH_LABEL = "Attach a file"
private const val SEND_LABEL = "Send"
private const val STOP_LABEL = "Stop reply"
private const val COMPOSER_TAG = "composer"
private const val FIELD_LABEL = "Message"

internal val WideBreakpoint = 1024.dp
internal val ColumnMaxWidth = 720.dp
internal val PhonePadX = 16.dp
internal val PhonePadTop = 16.dp
internal val PhonePadBottom = 20.dp
internal val DeskPadX = 16.dp
internal val DeskPadTop = 24.dp
internal val WidePadX = 48.dp
internal val WidePadTop = 40.dp
internal val DeskPadBottom = 32.dp
private val PanePad = 20.dp
internal val DeskDockBottom = 16.dp
internal val WideDockBottom = 24.dp
internal val DockGap = 8.dp
private val JumpLift = 12.dp
private val ComposerMaxField = 220.dp
private val ComposerPopupWidth = 300.dp
private val ComposerPopupMaxHeight = 380.dp
private val ComposerPopupGap = 8.dp
private val SendButtonShape = RoundedCornerShape(9.dp)
private val SendButtonSize = 32.dp
private val CoarseTouchFloor = 44.dp
private val FineToolSize = 30.dp

internal val DeskStarters = listOf(
    Crew.Dana to "Summarize this week’s spending",
    Crew.Rena to "Plan my Saturday",
    Crew.Koda to "Start a small website project",
    Crew.Kala to "Remind me to stretch at 4pm",
)

internal val PhoneStarterList = listOf(
    Crew.Koda to "Build a menu page for my warung",
    Crew.Maya to "Turn a photo of my price list into an order form",
    Crew.Nomi to "What can I build in 10 minutes?",
    Crew.Rena to "Remind me to check pre-orders at 4pm",
)

val LocalShareText = staticCompositionLocalOf<((String) -> Unit)?> { null }

@Composable
fun ChatScreen(
    viewModel: ChatViewModel,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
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
        onStop = viewModel::stopTurn,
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
    onSendAnswer: ((String) -> Unit)? = null,
    onRetrySend: (String) -> Unit = {},
    onDiscardSend: (String) -> Unit = {},
    showAppBar: Boolean = true,
    placeholder: String = PLACEHOLDER,
    feedback: Map<String, ReplyFeedbackState> = emptyMap(),
    replies: ReplyHandlers = ReplyHandlers(),
    onAttach: (() -> Unit)? = null,
    onRetryFile: (String) -> Unit = {},
    onRemoveFile: (String) -> Unit = {},
    onSelectModel: ((String) -> Unit)? = null,
    onStop: (() -> Unit)? = null,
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
    BoxWithConstraints(modifier.fillMaxSize().background(Nv.bg).testTag(CHAT_SCREEN_TAG)) {
        val phone = isPhoneLayout()
        val dismissOnTap = phone || NomiTheme.coarsePointer
        val tapToDismiss = Modifier.dismissKeyboardOnTap(dismissOnTap, { composerFocused }, dismissKeyboard)
        val pane = !phone && !showAppBar
        val wide = !phone && !pane && maxWidth >= WideBreakpoint
        val shownTitle = title.ifBlank { UNTITLED }
        val activeRun = chat?.activeAgent != null || chat?.draft != null || composer.sending
        val modelOptions = remember(composer.models) { toNvModelOptions(composer.models) }

        Column(Modifier.fillMaxSize().safeDrawingPadding().imePadding()) {
            if (showAppBar) {
                Box(tapToDismiss) {
                    if (phone) {
                        PhoneChatNavBar(shownTitle, onBack = onBack, who = chat?.let(::answering))
                    } else {
                        val headerAgent = chat?.let(::answering)
                        val headerSubtitle = listOfNotNull(
                            composer.modelLabel,
                            chat?.activeAgent?.let { "${Crew.forAgentType(it.agentType).displayName}$WORKING_SUFFIX" },
                        ).joinToString(" · ").ifEmpty { null }
                        NvTopBar(
                            title = shownTitle,
                            subtitle = headerSubtitle,
                            frosted = true,
                            onBack = onBack,
                            backLabel = BACK_LABEL,
                            leading = {
                                Mascot(
                                    agent = headerAgent?.crew ?: Crew.Nomi,
                                    size = 32.dp,
                                    working = chat?.activeAgent != null,
                                )
                            },
                        )
                    }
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
                val enter = fadeIn(NvMotion.tween<Float>(NvMotion.baseMs))
                val exit = fadeOut(NvMotion.tween<Float>(NvMotion.fastMs))
                AnimatedContent(
                    targetState = threadStage,
                    transitionSpec = { enter togetherWith exit },
                    label = "chat-thread-stage",
                ) { stage ->
                    Box(Modifier.fillMaxSize()) {
                        when (stage) {
                            0 -> ChatThreadShimmer(
                                label = LOADING,
                                modifier = Modifier.align(Alignment.TopCenter),
                            )
                            1 -> EmptyThread(
                                phone = phone,
                                onSuggestion = onSuggestion,
                                modifier = Modifier.padding(pad).align(if (phone) Alignment.BottomCenter else Alignment.Center),
                            )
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
            val blocked = blockedReason(composer.files)
            val waiting = composer.sending || blocked == Blocked.Uploading
            val attached = composer.files.any { it.status == UploadStatus.Ready }
            val files: (@Composable () -> Unit)? = if (composer.files.isEmpty() && composer.filesNote == null) null else {
                { ComposerFiles(composer.files, composer.filesNote, phone, onRetryFile, onRemoveFile) }
            }
            val modelSheetOpen = remember { mutableStateOf(false) }
            val canPickModel = composer.models.isNotEmpty() && onSelectModel != null
            val trackComposerFocus = Modifier.onFocusChanged { composerFocused = it.hasFocus }
            if (phone) {
                notices.forEach { message ->
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = message,
                        modifier = Modifier.padding(horizontal = PhonePadX).padding(bottom = DockGap),
                    )
                }
                PhoneComposer(
                    value = composer.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = placeholder,
                    modifier = trackComposerFocus,
                    sending = activeRun,
                    onStop = onStop,
                    model = composer.modelLabel,
                    onModel = if (canPickModel) ({ modelSheetOpen.value = true }) else null,
                    waiting = waiting,
                    onAttach = onAttach,
                    files = files,
                    attached = attached,
                    blocked = blockedLine(blocked),
                    aura = true,
                    active = activeRun,
                )
                if (canPickModel && modelSheetOpen.value) {
                    NvModalSurface(
                        onDismiss = { modelSheetOpen.value = false },
                        title = "Model",
                    ) {
                        NvModelPickerContent(
                            options = modelOptions,
                            onSelect = { key ->
                                onSelectModel?.invoke(key)
                                modelSheetOpen.value = false
                            },
                        )
                    }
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
                    notices.forEach { message ->
                        NvStateBanner(kind = NvStateKind.Error, title = message)
                    }
                    NvDesktopComposer(
                        value = composer.draft,
                        onValueChange = onDraftChange,
                        onSend = onSend,
                        placeholder = if (placeholder == PLACEHOLDER) DESK_PLACEHOLDER else placeholder,
                        modifier = trackComposerFocus,
                        model = composer.modelLabel,
                        models = composer.models,
                        onPickModel = onSelectModel,
                        waiting = waiting,
                        active = activeRun,
                        onStop = onStop,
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

internal fun toNvModelOptions(groups: List<ModelMenuGroup>): List<NvModelOption> =
    groups.flatMap { group ->
        val normalized = when {
            group.group.contains("nomi", ignoreCase = true) -> "Nomi Credits"
            group.group.contains("key", ignoreCase = true) || group.group.contains("byok", ignoreCase = true) -> "Your API keys"
            else -> group.group
        }
        group.models.map { option ->
            NvModelOption(
                key = option.key,
                label = option.label,
                group = normalized,
                subtitle = option.source,
                selected = option.chosen,
            )
        }
    }

internal fun toNvStarterChips(list: List<Pair<Crew, String>>): List<NvStarterChip> =
    list.mapIndexed { index, (crew, label) ->
        NvStarterChip(
            id = "${crew.name}-$index",
            label = label,
            crew = crew,
            prompt = withMention(label, crew),
        )
    }

@Composable
internal fun NvDesktopComposer(
    value: String,
    onValueChange: (String) -> Unit,
    onSend: () -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
    model: String? = null,
    models: List<ModelMenuGroup> = emptyList(),
    onPickModel: ((String) -> Unit)? = null,
    waiting: Boolean = false,
    active: Boolean = false,
    onStop: (() -> Unit)? = null,
    onAttach: (() -> Unit)? = null,
    files: (@Composable () -> Unit)? = null,
    attached: Boolean = false,
    blocked: String? = null,
    focus: FocusRequester? = null,
) {
    var fieldValue by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    if (fieldValue.text != value) {
        fieldValue = TextFieldValue(value, TextRange(value.length))
    }
    var focused by remember { mutableStateOf(false) }
    var pickerOpen by remember { mutableStateOf(false) }
    val coarse = NomiTheme.coarsePointer
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    val canSend = (value.isNotBlank() || attached) && blocked == null && !waiting
    val canPickModel = model != null && models.isNotEmpty() && onPickModel != null
    val modelOptions = remember(models) { toNvModelOptions(models) }
    val gapPx = with(LocalDensity.current) { ComposerPopupGap.roundToPx() }
    val toolSize = if (coarse) CoarseTouchFloor else FineToolSize
    val sendTouchSize = if (coarse) CoarseTouchFloor else SendButtonSize

    fun send() {
        if (!canSend) return
        if (coarse) {
            keyboard?.hide()
            focusManager.clearFocus()
        }
        onSend()
    }

    NvComposerFrame(
        focused = focused,
        active = active,
        modifier = modifier.fillMaxWidth(),
    ) {
        Column(
            Modifier
                .testTag(COMPOSER_TAG)
                .fillMaxWidth()
                .padding(horizontal = 13.dp, vertical = 11.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            files?.invoke()
            BasicTextField(
                value = fieldValue,
                onValueChange = { next ->
                    val edited = next.text != fieldValue.text
                    fieldValue = next
                    if (edited) onValueChange(next.text)
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = ComposerMaxField)
                    .padding(horizontal = 3.dp, vertical = 2.dp)
                    .onFocusChanged { focused = it.isFocused }
                    .onPreviewKeyEvent { event ->
                        val enter = event.key == Key.Enter || event.key == Key.NumPadEnter
                        if (event.type == KeyEventType.KeyDown && enter && !event.isShiftPressed) {
                            send()
                            true
                        } else {
                            false
                        }
                    }
                    .semantics { contentDescription = FIELD_LABEL }
                    .then(if (focus != null) Modifier.focusRequester(focus) else Modifier),
                textStyle = NvType.body.copy(color = Nv.text),
                cursorBrush = SolidColor(Nv.accent),
                decorationBox = { inner ->
                    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterStart) {
                        if (fieldValue.text.isEmpty()) {
                            BasicText(
                                text = placeholder,
                                style = NvType.body.copy(color = Nv.text3),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        inner()
                    }
                },
            )
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (onAttach != null) {
                    val attachInteraction = remember { MutableInteractionSource() }
                    val attachHovered by attachInteraction.collectIsHoveredAsState()
                    Box(
                        Modifier
                            .size(toolSize)
                            .clip(NvShapes.sm)
                            .background(if (attachHovered) Nv.surfaceHover else Color.Transparent, NvShapes.sm)
                            .clickable(
                                interactionSource = attachInteraction,
                                indication = null,
                                role = Role.Button,
                                onClick = onAttach,
                            )
                            .semantics { contentDescription = ATTACH_LABEL },
                        contentAlignment = Alignment.Center,
                    ) {
                        DsIcon(Lucide.Plus, 15.dp, if (attachHovered) Nv.text else Nv.text2)
                    }
                }
                if (blocked != null) {
                    BasicText(
                        text = blocked,
                        style = NvType.meta.copy(color = Nv.text2),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                } else {
                    Spacer(Modifier.weight(1f))
                }
                if (canPickModel && model != null && onPickModel != null) {
                    Box {
                        val chipInteraction = remember { MutableInteractionSource() }
                        val chipHovered by chipInteraction.collectIsHoveredAsState()
                        Row(
                            Modifier
                                .heightIn(min = toolSize)
                                .clip(NvShapes.pill)
                                .background(if (chipHovered || pickerOpen) Nv.surfaceHover else Nv.surface2, NvShapes.pill)
                                .border(1.dp, if (pickerOpen) Nv.borderStrong else Nv.border, NvShapes.pill)
                                .clickable(
                                    interactionSource = chipInteraction,
                                    indication = null,
                                    role = Role.Button,
                                ) { pickerOpen = !pickerOpen }
                                .semantics { contentDescription = "Model: $model" }
                                .padding(horizontal = 10.dp),
                            horizontalArrangement = Arrangement.spacedBy(5.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            DsIcon(Lucide.Cpu, 12.dp, Nv.text2)
                            BasicText(
                                text = model,
                                style = NvType.meta.copy(fontWeight = FontWeight.Medium, color = Nv.text2),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.widthIn(max = 180.dp),
                            )
                            DsIcon(Lucide.ChevronDown, 12.dp, Nv.text3)
                        }
                        if (pickerOpen) {
                            Popup(
                                popupPositionProvider = remember(gapPx) { AboveEndPopup(gapPx) },
                                onDismissRequest = { pickerOpen = false },
                                properties = PopupProperties(focusable = true),
                            ) {
                                Column(
                                    Modifier
                                        .width(ComposerPopupWidth)
                                        .heightIn(max = ComposerPopupMaxHeight)
                                        .clip(NvShapes.lg)
                                        .background(Nv.elevated, NvShapes.lg)
                                        .border(1.dp, Nv.borderStrong, NvShapes.lg)
                                        .verticalScroll(rememberScrollState()),
                                ) {
                                    NvModelPickerContent(
                                        options = modelOptions,
                                        onSelect = { key ->
                                            onPickModel(key)
                                            pickerOpen = false
                                        },
                                    )
                                }
                            }
                        }
                    }
                }
                if (active && onStop != null) {
                    Box(
                        Modifier
                            .size(sendTouchSize)
                            .clickable(role = Role.Button, onClick = onStop)
                            .semantics { contentDescription = STOP_LABEL },
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(
                            Modifier
                                .size(SendButtonSize)
                                .clip(SendButtonShape)
                                .background(Nv.text, SendButtonShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            DsIcon(Lucide.Square, 12.dp, Nv.bg)
                        }
                    }
                } else {
                    Box(
                        Modifier
                            .size(sendTouchSize)
                            .clickable(enabled = canSend, role = Role.Button, onClick = ::send)
                            .semantics {
                                contentDescription = SEND_LABEL
                                if (!canSend) disabled()
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(
                            Modifier
                                .size(SendButtonSize)
                                .clip(SendButtonShape)
                                .background(if (canSend) Nv.accent else Nv.surface2, SendButtonShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            DsIcon(Lucide.ArrowUp, 15.dp, if (canSend) Nv.accentInk else Nv.text3)
                        }
                    }
                }
            }
        }
    }
}

private class AboveEndPopup(private val gapPx: Int) : PopupPositionProvider {
    override fun calculatePosition(
        anchorBounds: IntRect,
        windowSize: IntSize,
        layoutDirection: LayoutDirection,
        popupContentSize: IntSize,
    ): IntOffset {
        val x = (anchorBounds.right - popupContentSize.width).coerceIn(0, maxOf(0, windowSize.width - popupContentSize.width))
        val y = (anchorBounds.top - popupContentSize.height - gapPx).coerceAtLeast(0)
        return IntOffset(x, y)
    }
}

@Composable
private fun EmptyThread(phone: Boolean, onSuggestion: (String) -> Unit, modifier: Modifier) {
    val list = if (phone) PhoneStarterList else DeskStarters
    val chips = remember(list) { toNvStarterChips(list) }
    Box(modifier.widthIn(max = ColumnMaxWidth).fillMaxWidth()) {
        NvStarterChips(
            chips = chips,
            onPick = { chip -> onSuggestion(chip.prompt) },
        )
    }
}

internal fun withMention(text: String, crew: Crew): String =
    if (crew == Crew.Nomi || text.trimStart().lowercase().startsWith("@${crew.displayName.lowercase()}")) text else "@${crew.displayName} $text"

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
    val atEnd by remember { derivedStateOf { !list.canScrollBackward } }
    val scope = rememberCoroutineScope()
    val lastRowKey = rows.lastOrNull()?.key
    val lastMessage = chat.messages.lastOrNull()
    LaunchedEffect(count, lastRowKey, chat.messages.size, lastMessage?.id, lastMessage?.content?.length, chat.draft?.text?.length, chat.activeAgent) {
        if (count > NO_ITEMS && list.canScrollBackward) list.scrollToLatest()
    }
    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = list,
            modifier = Modifier.fillMaxSize(),
            contentPadding = pad,
            reverseLayout = true,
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

internal suspend fun LazyListState.scrollToLatest() {
    if (layoutInfo.visibleItemsInfo.none { it.index == NO_ITEMS }) animateScrollToItem(NO_ITEMS)
    scrollToItem(NO_ITEMS, NO_ITEMS)
}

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

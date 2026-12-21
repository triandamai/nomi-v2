package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.ComposerAgent
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.thread.ModelMenuGroup
import ai.nomi.designsystem.ds.thread.PhoneChatNavBar
import ai.nomi.designsystem.ds.thread.PhoneComposer
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvAuraHalo
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvModelPickerContent
import ai.nomi.designsystem.v4.NvStarterChips
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvType
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val NEW_CHAT_SCREEN_TAG = "new-chat-screen"

private const val NEW_CHAT = "New chat"
private const val BLANK_TITLE = "What should the crew pick up?"
private const val INTRO = "What should we get done? Ask Nomi, or hand it straight to someone on the crew."

private val PhoneStackTop = 28.dp
private val PhoneStackGap = 16.dp
private val PhoneMascot = 40.dp
private val PhoneHalo = 180.dp
private val DeskStackGap = 16.dp
private val DeskMascot = 52.dp
private val DeskHalo = 144.dp

@Composable
fun NewChatScreen(viewModel: NewChatViewModel, onStarted: (String) -> Unit, onBack: () -> Unit, modifier: Modifier = Modifier) {
    val draft by viewModel.draft.collectAsStateWithLifecycle()
    val busy by viewModel.busy.collectAsStateWithLifecycle()
    val error by viewModel.error.collectAsStateWithLifecycle()
    val modelLabel by viewModel.modelLabel.collectAsStateWithLifecycle()
    val models by viewModel.models.collectAsStateWithLifecycle()
    NewChatContent(
        draft = draft,
        busy = busy,
        error = error,
        onDraftChange = viewModel::onDraftChange,
        onSend = { viewModel.start(onStarted) },
        onStarter = { text -> viewModel.startWith(text, onStarted) },
        onBack = onBack,
        modifier = modifier,
        modelLabel = modelLabel,
        models = models,
        onSelectModel = viewModel::selectModel,
    )
}

@Composable
fun NewChatContent(
    draft: String,
    busy: Boolean,
    error: String?,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onStarter: (String) -> Unit,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
    modelLabel: String? = null,
    models: List<ModelMenuGroup> = emptyList(),
    onSelectModel: ((String) -> Unit)? = null,
) {
    val phone = isPhoneLayout()
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    var composerFocused by remember { mutableStateOf(false) }
    val dismissKeyboard = remember(focusManager, keyboard) {
        {
            keyboard?.hide()
            focusManager.clearFocus()
        }
    }
    val tapToDismiss = Modifier.dismissKeyboardOnTap(phone || NomiTheme.coarsePointer, { composerFocused }, dismissKeyboard)
    val trackComposerFocus = Modifier.onFocusChanged { composerFocused = it.hasFocus }
    val field = remember { FocusRequester() }
    val focusOnOpen: @Composable () -> Unit = { FocusOnOpen(field) }
    val list = if (phone) PhoneStarterList else DeskStarters
    val starterChips = remember(list) { toNvStarterChips(list) }
    val modelOptions = remember(models) { toNvModelOptions(models) }
    val notice: @Composable (Modifier) -> Unit = { m ->
        if (error != null) NvStateBanner(kind = NvStateKind.Error, title = error, modifier = m)
    }
    val modelSheetOpen = remember { mutableStateOf(false) }
    val canPickModel = models.isNotEmpty() && onSelectModel != null

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .safeDrawingPadding()
            .imePadding()
            .testTag(NEW_CHAT_SCREEN_TAG),
    ) {
        if (phone) {
            focusOnOpen()
            Box(tapToDismiss) {
                PhoneChatNavBar(NEW_CHAT, onBack = onBack, who = ComposerAgent(Crew.Nomi, "Nomi"))
            }
            Column(
                Modifier
                    .weight(FILL)
                    .fillMaxWidth()
                    .then(tapToDismiss)
                    .verticalScroll(rememberScrollState())
                    .padding(start = PhonePadX, end = PhonePadX, top = PhonePadTop, bottom = PhonePadBottom),
            ) {
                Column(
                    Modifier.fillMaxWidth().padding(top = PhoneStackTop),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(PhoneStackGap),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        NvAuraHalo(size = PhoneHalo, active = busy)
                        Mascot(Crew.Nomi, PhoneMascot, working = busy)
                    }
                    BasicText(
                        text = BLANK_TITLE,
                        style = NvType.title.copy(
                            fontSize = 22.sp,
                            lineHeight = 28.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = Nv.text,
                            textAlign = TextAlign.Center,
                        ),
                        modifier = Modifier.fillMaxWidth(),
                    )
                    BasicText(
                        text = INTRO,
                        style = NvType.body.copy(color = Nv.text2, textAlign = TextAlign.Center),
                        modifier = Modifier.fillMaxWidth(),
                    )
                    NvStarterChips(
                        chips = starterChips,
                        onPick = { chip -> onStarter(chip.prompt) },
                    )
                }
            }
            notice(Modifier.padding(horizontal = PhonePadX).padding(bottom = DockGap))
            PhoneComposer(
                value = draft,
                onValueChange = onDraftChange,
                onSend = onSend,
                placeholder = PLACEHOLDER,
                modifier = trackComposerFocus,
                model = modelLabel,
                onModel = if (canPickModel) ({ modelSheetOpen.value = true }) else null,
                waiting = busy,
                focus = field,
                aura = true,
                active = busy,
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
            BoxWithWidth { wide ->
                focusOnOpen()
                val padX = if (wide) WidePadX else DeskPadX
                Column(Modifier.fillMaxSize()) {
                    Box(
                        Modifier
                            .weight(FILL)
                            .fillMaxWidth()
                            .then(tapToDismiss)
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = padX)
                            .padding(top = if (wide) WidePadTop else DeskPadTop),
                    ) {
                        Column(
                            Modifier
                                .align(Alignment.Center)
                                .widthIn(max = ColumnMaxWidth)
                                .fillMaxWidth()
                                .padding(bottom = DeskPadBottom),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(DeskStackGap),
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                NvAuraHalo(size = DeskHalo, active = busy)
                                Mascot(Crew.Nomi, DeskMascot, working = busy)
                            }
                            BasicText(
                                text = BLANK_TITLE,
                                style = NvType.title.copy(
                                    fontSize = 28.sp,
                                    lineHeight = 34.sp,
                                    letterSpacing = (-0.6f).sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = Nv.text,
                                    textAlign = TextAlign.Center,
                                ),
                                modifier = Modifier.fillMaxWidth(),
                            )
                            NvStarterChips(
                                chips = starterChips,
                                onPick = { chip -> onStarter(chip.prompt) },
                            )
                        }
                    }
                    Column(
                        Modifier
                            .align(Alignment.CenterHorizontally)
                            .padding(horizontal = padX)
                            .padding(bottom = if (wide) WideDockBottom else DeskDockBottom)
                            .widthIn(max = ColumnMaxWidth)
                            .fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(DockGap),
                    ) {
                        notice(Modifier)
                        NvDesktopComposer(
                            value = draft,
                            onValueChange = onDraftChange,
                            onSend = onSend,
                            placeholder = DESK_PLACEHOLDER,
                            modifier = trackComposerFocus,
                            model = modelLabel,
                            models = models,
                            onPickModel = onSelectModel,
                            waiting = busy,
                            active = busy,
                            focus = field,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun BoxWithWidth(content: @Composable (wide: Boolean) -> Unit) {
    BoxWithConstraints(Modifier.fillMaxSize()) { content(maxWidth >= WideBreakpoint) }
}

@Composable
private fun FocusOnOpen(field: FocusRequester) {
    val fingers = NomiTheme.coarsePointer
    LaunchedEffect(Unit) { if (!fingers) field.requestFocus() }
}

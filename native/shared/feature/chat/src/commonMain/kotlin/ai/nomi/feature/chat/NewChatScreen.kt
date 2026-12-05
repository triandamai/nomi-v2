package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.ComposerAgent
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.thread.ChatComposer
import ai.nomi.designsystem.ds.thread.PhoneChatNavBar
import ai.nomi.designsystem.ds.thread.PhoneComposer
import ai.nomi.designsystem.ds.thread.PhoneStarters
import ai.nomi.designsystem.ds.thread.Starter
import ai.nomi.designsystem.ds.thread.Starters
import ai.nomi.designsystem.ds.Crew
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
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val NEW_CHAT_SCREEN_TAG = "new-chat-screen"

/** `nav_new_chat`: the phone nav bar's title. */
private const val NEW_CHAT = "New chat"
/** `chat_blank_title`: the question over the blank chat. */
private const val BLANK_TITLE = "What should the crew pick up?"
/** `home_intro`: the line under it on a phone. */
private const val INTRO = "What should we get done? Ask Nomi, or hand it straight to someone on the crew."

private val PhoneStackTop = 48.dp
private val PhoneStackGap = 20.dp
private val PhoneMascot = 32.dp
private val DeskStackGap = 24.dp

/** The blank chat's screen: its first message makes the chat, then [onStarted] opens it in place of this one. */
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

/**
 * `routes/(app)/chat/new/+page.svelte`. On a phone: the nav bar, Nomi's mascot over the question and the line under
 * it, the starters, then the phone's composer. On a desktop: the question, the starters, then the composer in a 720
 * column. The model menu has no data here, so it is left out.
 */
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
    models: List<ai.nomi.designsystem.ds.thread.ModelMenuGroup> = emptyList(),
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
    val items = remember(list) { list.map { (crew, label) -> Starter(crew, label, "→ ${crew.name.lowercase()}") } }
    val pick = { index: Int -> list[index].let { (crew, label) -> onStarter(withMention(label, crew)) } }
    val notice: @Composable (Modifier) -> Unit = { m -> if (error != null) ErrorCallout(error, m) }
    val modelSheetOpen = remember { androidx.compose.runtime.mutableStateOf(false) }
    val canPickModel = models.isNotEmpty() && onSelectModel != null
    Column(modifier.fillMaxSize().background(Ds.bg).safeDrawingPadding().imePadding().testTag(NEW_CHAT_SCREEN_TAG)) {
        if (phone) {
            focusOnOpen()
            Box(tapToDismiss) {
                PhoneChatNavBar(NEW_CHAT, onBack = onBack, who = ComposerAgent(Crew.Nomi, "Nomi"))
            }
            Column(
                Modifier.weight(FILL).fillMaxWidth().then(tapToDismiss).verticalScroll(rememberScrollState())
                    .padding(start = PhonePadX, end = PhonePadX, top = PhonePadTop, bottom = PhonePadBottom),
            ) {
                Column(
                    Modifier.fillMaxWidth().padding(top = PhoneStackTop),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(PhoneStackGap),
                ) {
                    Mascot(Crew.Nomi, PhoneMascot)
                    DsText(BLANK_TITLE, Ds.phoneDisplay.copy(textAlign = TextAlign.Center), Ds.text, Modifier.fillMaxWidth(), weight = FontWeight.SemiBold)
                    DsText(INTRO, Ds.body.copy(textAlign = TextAlign.Center), Ds.text2, Modifier.fillMaxWidth())
                    PhoneStarters(items, pick)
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
            )
            if (canPickModel) {
                ai.nomi.designsystem.ds.thread.PhoneModelSheet(
                    open = modelSheetOpen.value,
                    groups = models,
                    onPick = { onSelectModel?.invoke(it) },
                    onClose = { modelSheetOpen.value = false },
                )
            }
        } else {
            BoxWithWidth { wide ->
                focusOnOpen()
                val padX = if (wide) WidePadX else DeskPadX
                Column(Modifier.fillMaxSize()) {
                    Box(Modifier.weight(FILL).fillMaxWidth().then(tapToDismiss).verticalScroll(rememberScrollState()).padding(horizontal = padX).padding(top = if (wide) WidePadTop else DeskPadTop)) {
                        Column(
                            Modifier.align(Alignment.Center).widthIn(max = ColumnMaxWidth).fillMaxWidth().padding(bottom = DeskPadBottom),
                            verticalArrangement = Arrangement.spacedBy(DeskStackGap),
                        ) {
                            DsText(BLANK_TITLE, Ds.display, Ds.text, weight = FontWeight.Medium)
                            Starters(items, pick)
                        }
                    }
                    Column(
                        Modifier.align(Alignment.CenterHorizontally).padding(horizontal = padX)
                            .padding(bottom = if (wide) WideDockBottom else DeskDockBottom).widthIn(max = ColumnMaxWidth).fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(DockGap),
                    ) {
                        notice(Modifier)
                        ChatComposer(
                            value = draft,
                            onValueChange = onDraftChange,
                            onSend = onSend,
                            placeholder = DESK_PLACEHOLDER,
                            modifier = trackComposerFocus,
                            model = modelLabel,
                            models = models,
                            onPickModel = onSelectModel,
                            waiting = busy,
                            pickerAbove = true,
                            focus = field,
                        )
                    }
                }
            }
        }
    }
}

/** Gives the content whether its own width is the roomy `lg:` one. */
@Composable
private fun BoxWithWidth(content: @Composable (wide: Boolean) -> Unit) {
    BoxWithConstraints(Modifier.fillMaxSize()) { content(maxWidth >= WideBreakpoint) }
}

/** Puts the caret in the composer once it is on screen, unless the pointer is a finger (it would raise the keyboard). */
@Composable
private fun FocusOnOpen(field: FocusRequester) {
    val fingers = NomiTheme.coarsePointer
    LaunchedEffect(Unit) { if (!fingers) field.requestFocus() }
}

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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.i18n.untitledChat
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.chat_desk_placeholder
import ai.nomi.feature.chat.resources.chat_placeholder
import ai.nomi.feature.chat.resources.newchat_intro
import ai.nomi.feature.chat.resources.newchat_title
import org.jetbrains.compose.resources.stringResource

const val NEW_CHAT_SCREEN_TAG = "new-chat-screen"

/** `nav_new_chat`: the phone nav bar's title. */
/** `chat_blank_title`: the question over the blank chat. */
/** `home_intro`: the line under it on a phone. */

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
    NewChatContent(
        draft = draft,
        busy = busy,
        error = error,
        onDraftChange = viewModel::onDraftChange,
        onSend = { viewModel.start(onStarted) },
        onStarter = { text -> viewModel.startWith(text, onStarted) },
        onBack = onBack,
        modifier = modifier,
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
    error: UiText?,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onStarter: (String) -> Unit,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    val phone = isPhoneLayout()
    // The page focuses its field on open, except on a finger (it would raise the keyboard).
    val field = remember { FocusRequester() }
    val focusOnOpen: @Composable () -> Unit = { FocusOnOpen(field) }
    val list = if (phone) PhoneStarterList else DeskStarters
    val labels = list.map { stringResource(it.second) }
    val items = remember(list, labels) { list.mapIndexed { i, (crew, _) -> Starter(crew, labels[i], "→ ${crew.name.lowercase()}") } }
    val pick = { index: Int -> onStarter(withMention(labels[index], list[index].first)) }
    val notice: @Composable (Modifier) -> Unit = { m -> if (error != null) ErrorCallout(error.resolve(), m) }
    Column(modifier.fillMaxSize().background(Ds.bg).safeDrawingPadding().imePadding().testTag(NEW_CHAT_SCREEN_TAG)) {
        if (phone) {
            focusOnOpen()
            PhoneChatNavBar(untitledChat(), onBack = onBack, who = ComposerAgent(Crew.Nomi, "Nomi"))
            Column(
                Modifier.weight(FILL).fillMaxWidth().verticalScroll(rememberScrollState())
                    .padding(start = PhonePadX, end = PhonePadX, top = PhonePadTop, bottom = PhonePadBottom),
            ) {
                Column(
                    Modifier.fillMaxWidth().padding(top = PhoneStackTop),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(PhoneStackGap),
                ) {
                    Mascot(Crew.Nomi, PhoneMascot)
                    DsText(stringResource(Res.string.newchat_title), Ds.phoneDisplay.copy(textAlign = TextAlign.Center), Ds.text, Modifier.fillMaxWidth(), weight = FontWeight.SemiBold)
                    DsText(stringResource(Res.string.newchat_intro), Ds.body.copy(textAlign = TextAlign.Center), Ds.text2, Modifier.fillMaxWidth())
                    PhoneStarters(items, pick)
                }
            }
            notice(Modifier.padding(horizontal = PhonePadX).padding(bottom = DockGap))
            PhoneComposer(value = draft, onValueChange = onDraftChange, onSend = onSend, placeholder = stringResource(Res.string.chat_placeholder), waiting = busy, focus = field)
        } else {
            BoxWithWidth { wide ->
                focusOnOpen()
                val padX = if (wide) WidePadX else DeskPadX
                Column(Modifier.fillMaxSize()) {
                    Box(Modifier.weight(FILL).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = padX).padding(top = if (wide) WidePadTop else DeskPadTop)) {
                        Column(
                            Modifier.align(Alignment.Center).widthIn(max = ColumnMaxWidth).fillMaxWidth().padding(bottom = DeskPadBottom),
                            verticalArrangement = Arrangement.spacedBy(DeskStackGap),
                        ) {
                            DsText(stringResource(Res.string.newchat_title), Ds.display, Ds.text, weight = FontWeight.Medium)
                            Starters(items, pick)
                        }
                    }
                    Column(
                        Modifier.align(Alignment.CenterHorizontally).padding(horizontal = padX)
                            .padding(bottom = if (wide) WideDockBottom else DeskDockBottom).widthIn(max = ColumnMaxWidth).fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(DockGap),
                    ) {
                        notice(Modifier)
                        ChatComposer(value = draft, onValueChange = onDraftChange, onSend = onSend, placeholder = stringResource(Res.string.chat_desk_placeholder), waiting = busy, pickerAbove = true, focus = field)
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

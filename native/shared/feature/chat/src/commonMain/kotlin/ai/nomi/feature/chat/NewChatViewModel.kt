package ai.nomi.feature.chat

import ai.nomi.data.ChatRepository
import ai.nomi.data.SessionRepository
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.uiText
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.newchat_failed

/** `home_start_failed`: the web's toast title when a chat didn't start. */
private val START_FAILED = uiText(Res.string.newchat_failed)

/**
 * A blank chat (`routes/(app)/chat/new`): the draft, and its first message, which makes the chat. [create] makes the
 * chat and gives its id; [send] sends the first message to it.
 */
class NewChatViewModel(
    private val create: suspend () -> String,
    private val send: suspend (sessionId: String, text: String) -> Unit,
    private val log: (String) -> Unit = {},
) : ViewModel() {
    constructor(sessions: SessionRepository, chats: ChatRepository, log: (String) -> Unit = {}) :
        this(sessions::create, chats::send, log)

    private val mutableDraft = MutableStateFlow("")
    val draft: StateFlow<String> = mutableDraft.asStateFlow()

    private val mutableBusy = MutableStateFlow(false)
    val busy: StateFlow<Boolean> = mutableBusy.asStateFlow()

    private val mutableError = MutableStateFlow<UiText?>(null)
    val error: StateFlow<UiText?> = mutableError.asStateFlow()

    /** The chat made by a start whose message didn't go, so the retry sends to it instead of making another. */
    private var createdId: String? = null

    fun onDraftChange(text: String) {
        mutableDraft.value = text
        mutableError.value = null
    }

    /** Creates the chat, sends the draft as its first message, then hands the chat's id to [onStarted]. */
    fun start(onStarted: (sessionId: String) -> Unit) {
        val text = mutableDraft.value.trim()
        if (text.isEmpty() || mutableBusy.value) return
        mutableBusy.value = true
        mutableError.value = null
        viewModelScope.launch {
            val id = createdId ?: try {
                create().also { createdId = it }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("new chat: creating failed: $e")
                mutableBusy.value = false
                mutableError.value = START_FAILED
                return@launch
            }
            // send only queues the message, so a throw means it was not queued: keep the draft, and retry into the same chat.
            try {
                send(id, text)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("new chat: first message failed: $e")
                mutableBusy.value = false
                mutableError.value = START_FAILED
                return@launch
            }
            mutableDraft.value = ""
            mutableBusy.value = false
            onStarted(id)
        }
    }

    /** A starter sent as it is, the way the web's starters start the chat. */
    fun startWith(text: String, onStarted: (sessionId: String) -> Unit) {
        if (mutableBusy.value) return
        mutableDraft.value = text
        start(onStarted)
    }
}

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

/** `home_start_failed`: the web's toast title when a chat didn't start. */
private const val START_FAILED = "Couldn’t start the chat"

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

    private val mutableError = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = mutableError.asStateFlow()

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
            val id = try {
                create()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("new chat: creating failed: $e")
                mutableBusy.value = false
                mutableError.value = START_FAILED
                return@launch
            }
            // The chat exists now: a message that didn't go is the chat's own failed-message state, never a second chat.
            try {
                send(id, text)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("new chat: first message failed: $e")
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

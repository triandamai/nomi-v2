package ai.nomi.feature.chat

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.ChatRepository
import ai.nomi.data.ModelsRepository
import ai.nomi.data.SessionRepository
import ai.nomi.designsystem.ds.thread.ModelMenuGroup
import ai.nomi.network.ModelOptionsDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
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
    private val modelsRepo: ModelsRepository? = null,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    constructor(
        sessions: SessionRepository,
        chats: ChatRepository,
        modelsRepo: ModelsRepository? = null,
        log: (String) -> Unit = {},
        errorCenter: AppErrorCenter? = null,
    ) : this(sessions::create, chats::send, modelsRepo, log, errorCenter)

    private var loadedModelOptions: ModelOptionsDto? = null
    private var selectedModelKey: String? = null

    private val mutableDraft = MutableStateFlow("")
    val draft: StateFlow<String> = mutableDraft.asStateFlow()

    private val mutableBusy = MutableStateFlow(false)
    val busy: StateFlow<Boolean> = mutableBusy.asStateFlow()

    private val mutableError = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = mutableError.asStateFlow()

    private val mutableModelLabel = MutableStateFlow<String?>(null)
    val modelLabel: StateFlow<String?> = mutableModelLabel.asStateFlow()

    private val mutableModels = MutableStateFlow<List<ModelMenuGroup>>(emptyList())
    val models: StateFlow<List<ModelMenuGroup>> = mutableModels.asStateFlow()

    /** The chat made by a start whose message didn't go, so the retry sends to it instead of making another. */
    private var createdId: String? = null

    init {
        if (modelsRepo != null) {
            viewModelScope.launch {
                val options = modelsRepo.options().getOrNull() ?: return@launch
                loadedModelOptions = options
                val current = options.current
                selectedModelKey = current?.key
                mutableModelLabel.value = current?.label
                mutableModels.value = buildModelMenuGroups(options, current?.key)
            }
        }
    }

    fun selectModel(key: String) {
        selectedModelKey = key
        val options = loadedModelOptions ?: return
        mutableModelLabel.value = options.groups.asSequence().flatMap { it.models.asSequence() }.firstOrNull { it.key == key }?.label
        mutableModels.value = buildModelMenuGroups(options, key)
    }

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
            val id = createdId ?: AppErrorHandler.run(
                context = "new chat: creating",
                onError = { error, raw ->
                    log("new chat: creating failed: $raw")
                    mutableBusy.value = false
                    mutableError.value = START_FAILED
                    errorCenter?.report(error) { start(onStarted) }
                },
            ) {
                create().also { createdId = it }
            } ?: return@launch
            val chosenKey = selectedModelKey
            if (chosenKey != null && modelsRepo != null) {
                modelsRepo.setChatModel(id, chosenKey)
            }
            // send only queues the message, so a throw means it was not queued: keep the draft, and retry into the same chat.
            val sent = AppErrorHandler.run(
                context = "new chat: first message",
                onError = { error, raw ->
                    log("new chat: first message failed: $raw")
                    mutableBusy.value = false
                    mutableError.value = START_FAILED
                    errorCenter?.report(error) { start(onStarted) }
                },
            ) {
                send(id, text)
            } != null
            if (!sent) return@launch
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

package ai.nomi.feature.chat

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.Executor
import ai.nomi.data.ModelOptionsDto
import ai.nomi.data.toOptionsDto
import ai.nomi.designsystem.ds.thread.ModelMenuGroup
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.observeSnapshot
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
 * A blank chat (`routes/(app)/chat/new`): the draft, and its first message, which makes the chat.
 */
class NewChatViewModel(
    private val driver: ChatCoreDriver,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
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
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Models,
                    extract = { (it as? SnapshotData.Models)?.value?.toOptionsDto() },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.DomainCollectionUpdated -> payload.collection == "models"
                            is DomainEvent.SynchronizationCompleted -> payload.scope in setOf("all", "models")
                            else -> false
                        }
                    },
                ).collect { options ->
                    loadedModelOptions = options
                    val activeKey = selectedModelKey ?: options.current?.key
                    selectedModelKey = activeKey
                    val label = options.groups.asSequence()
                        .flatMap { it.models.asSequence() }
                        .firstOrNull { it.key == activeKey }?.label
                        ?: options.current?.takeIf { it.key == activeKey }?.label
                        ?: options.current?.label
                    mutableModelLabel.value = label
                    mutableModels.value = buildModelMenuGroups(options, activeKey)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("new chat: observe models failed: ${e.message}")
            }
        }
    }

    fun selectModel(key: String) {
        selectedModelKey = key
        loadedModelOptions?.let { options ->
            mutableModelLabel.value = options.groups.asSequence().flatMap { it.models.asSequence() }.firstOrNull { it.key == key }?.label
                ?: mutableModelLabel.value
            mutableModels.value = buildModelMenuGroups(options, key)
        }
        viewModelScope.launch {
            Executor.run(
                context = "new chat: set default model",
                onError = { error, raw ->
                    log("new chat: set default model failed: $raw")
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.SetDefaultModel(modelId = key))
            }
        }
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
        val chosenKey = selectedModelKey
        viewModelScope.launch {
            val id = createdId ?: Executor.run(
                context = "new chat: creating",
                onError = { error, raw ->
                    log("new chat: creating failed: $raw")
                    mutableBusy.value = false
                    mutableError.value = START_FAILED
                    errorCenter?.report(error) { start(onStarted) }
                },
            ) {
                val outcome = driver.execute(CoreCommand.CreateChat(modelId = chosenKey))
                val newId = (outcome.result as? CommandResultData.Created)?.id
                    ?: error("Missing created chat id")
                newId.also { createdId = it }
            } ?: return@launch
            // Send only queues the message, so a throw means it was not queued: keep the draft, and retry into the same chat.
            val sent = Executor.run(
                context = "new chat: first message",
                onError = { error, raw ->
                    log("new chat: first message failed: $raw")
                    mutableBusy.value = false
                    mutableError.value = START_FAILED
                    errorCenter?.report(error) { start(onStarted) }
                },
            ) {
                driver.execute(CoreCommand.SendMessage(sessionId = id, text = text, modelId = chosenKey))
            } != null
            if (!sent) return@launch
            createdId = null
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

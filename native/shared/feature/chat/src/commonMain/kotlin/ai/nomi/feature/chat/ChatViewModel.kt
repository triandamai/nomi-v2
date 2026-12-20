package ai.nomi.feature.chat

import ai.nomi.data.AgentActivity
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.ApprovalOutcome
import ai.nomi.data.ChatState
import ai.nomi.data.Draft
import ai.nomi.data.Executor
import ai.nomi.data.ModelChoiceDto
import ai.nomi.data.ModelOptionsDto
import ai.nomi.data.SnapshotJson
import ai.nomi.data.toChatState
import ai.nomi.data.toOptionsDto
import ai.nomi.data.toSessions
import ai.nomi.designsystem.ds.thread.ModelMenuGroup
import ai.nomi.designsystem.ds.thread.ModelMenuOption
import ai.nomi.driver.AttachmentScope
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.EventStreamItem
import ai.nomi.driver.LiveFilter
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.ComposerUploads
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.blockedReason
import ai.nomi.network.ApiConfig
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.decodeFromJsonElement
import ai.nomi.driver.RegenerateStyle as DriverRegenerateStyle
import kotlin.concurrent.Volatile

private const val MESSAGE_SEND_FAILED = "Couldn't send. Check your connection and try again."
private const val PENDING_AGENT_SESSION_ID = "pending"
private const val APPROVAL_FAILED = "Failed to record your decision."
private const val MODEL_CHANGE_FAILED = "Couldn't switch model. Try again."

private const val MESSAGE_RETRY_FAILED = "Couldn't retry that message. Try again."
private const val MESSAGE_DISCARD_FAILED = "Couldn't remove that message. Try again."
private const val FEEDBACK_FAILED = "Couldn't save your feedback. Try again."
private const val DELETE_FAILED = "Couldn't delete it. Try again."
private const val REGENERATE_FAILED = "Couldn't ask again. Try again in a moment."
private const val SHARE_FAILED = "Couldn't make the link. Try again."

/** The composer: the draft, a send in flight, a failure to show, and the files picked for the next message. */
data class ChatComposerState(
    val draft: String = "",
    val sending: Boolean = false,
    val error: String? = null,
    val files: List<ComposerUpload> = emptyList(),
    /** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it was taken out. */
    val filesNote: String? = null,
    val modelLabel: String? = null,
    val models: List<ModelMenuGroup> = emptyList(),
)

internal fun buildModelMenuGroups(options: ModelOptionsDto, selectedKey: String?): List<ModelMenuGroup> {
    val nomiModels = options.groups
        .filter { it.source == "admin" }
        .flatMap { group ->
            group.models.filter { it.enabled && !it.locked }.map { opt ->
                ModelMenuOption(opt.key, opt.label, "Nomi credits", opt.key == selectedKey)
            }
        }
    val ownModels = options.groups
        .filter { it.source != "admin" }
        .flatMap { group ->
            group.models.filter { it.enabled && !it.locked }.map { opt ->
                ModelMenuOption(opt.key, opt.label, group.label, opt.key == selectedKey)
            }
        }
    return buildList {
        if (nomiModels.isNotEmpty()) add(ModelMenuGroup("Nomi credits", nomiModels))
        if (ownModels.isNotEmpty()) add(ModelMenuGroup("Your keys", ownModels))
    }
}

private fun RegenerateStyle.toDriverStyle(): DriverRegenerateStyle = when (this) {
    RegenerateStyle.Again -> DriverRegenerateStyle.Default
    RegenerateStyle.Shorter -> DriverRegenerateStyle.Shorter
    RegenerateStyle.Longer -> DriverRegenerateStyle.Longer
    RegenerateStyle.List -> DriverRegenerateStyle.Simpler
}

/**
 * Where the person's decision on one approval card stands. [sent] stays true once the server took it, until the
 * card itself flips (over realtime); [expired] means the turn behind the card moved on, so deciding can't help.
 */
data class ApprovalState(val sending: Boolean = false, val sent: Boolean = false, val error: String? = null, val expired: Boolean = false)

/**
 * One open chat. Created per navigation entry, so the chat's realtime binding lives exactly as long as the entry is
 * on the back stack: bound in init, released in [onCleared]. Call from the main thread (ViewModels are).
 */
class ChatViewModel(
    val sessionId: String,
    private val driver: ChatCoreDriver,
    apiConfig: ApiConfig? = null,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private var loadedModelOptions: ModelOptionsDto? = null
    private var selectedModelKey: String? = null
    private var isForeground: Boolean = false

    @Volatile
    private var outboxIdsByMessageId: Map<String, String> = emptyMap()
    private var olderCursor: String? = null
    private var loadingOlder: Boolean = false

    private val mutableSnapshot = MutableStateFlow<ChatState?>(null)
    private val mutableLiveDraft = MutableStateFlow<Draft?>(null)
    private val mutableLiveThinking = MutableStateFlow<String?>(null)
    private val mutableLivePhase = MutableStateFlow<AgentActivity?>(null)
    private val mutableLiveSteps = MutableStateFlow<List<AgentActivity>>(emptyList())
    private val mutableLastError = MutableStateFlow<String?>(null)
    private val mutableAccessLost = MutableStateFlow(false)
    private val mutableTitle = MutableStateFlow("")
    private val mutableHasMoreOlder = MutableStateFlow(false)
    private val mutableComposer = MutableStateFlow(ChatComposerState())

    /** Null until the store's first read. */
    val chat: StateFlow<ChatState?> = combine(
        mutableSnapshot,
        mutableLiveDraft,
        combine(mutableLiveThinking, mutableLiveSteps) { t, s -> t to s },
        mutableLivePhase,
        combine(mutableLastError, mutableAccessLost) { err, lost -> err to lost },
    ) { snap, liveDraft, (liveThinking, liveSteps), livePhase, (lastError, accessLost) ->
        if (snap == null && liveDraft == null && liveThinking == null && livePhase == null && liveSteps.isEmpty() && lastError == null && !accessLost) {
            null
        } else {
            val base = snap ?: ChatState(messages = emptyList(), draft = null, activeAgent = null)
            base.copy(
                draft = liveDraft ?: base.draft,
                activeAgent = livePhase ?: base.activeAgent,
                lastError = lastError ?: base.lastError,
                accessLost = accessLost || base.accessLost,
                liveThinking = liveThinking ?: base.liveThinking,
                liveSteps = liveSteps.ifEmpty { base.liveSteps },
            )
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, null)

    /** The chat's name, empty until the server names it. */
    val title: StateFlow<String> = mutableTitle.asStateFlow()

    /** Whether earlier messages can be loaded for this chat. */
    val hasMoreOlder: StateFlow<Boolean> = mutableHasMoreOlder.asStateFlow()

    private val uploads = ComposerUploads(viewModelScope, driver, AttachmentScope.Chat(sessionId), log)

    /** Whether the composer offers Attach. */
    val canAttach: Boolean get() = true

    val composer: StateFlow<ChatComposerState> =
        combine(mutableComposer, uploads.chips, uploads.removedLine) { composer, chips, note ->
            composer.copy(files = chips, filesNote = note)
        }.stateIn(viewModelScope, SharingStarted.Eagerly, mutableComposer.value)

    init {
        viewModelScope.launch {
            runLogged("chat $sessionId: bind") {
                driver.execute(CoreCommand.BindChat(sessionId))
            }
        }
        viewModelScope.launch {
            runLogged("chat $sessionId: refresh models") {
                driver.execute(CoreCommand.Refresh(SyncScope.Models))
            }
        }
        observeChatSnapshot()
        observeChatEvents()
        observeLiveUpdates()
        observeChatTitle()
        observeModels()
    }

    private fun observeChatSnapshot() {
        viewModelScope.launch {
            runLogged("chat $sessionId: observe snapshot") {
                driver.observeSnapshot(
                    query = SnapshotQuery.Chat(sessionId),
                    extract = { (it as? SnapshotData.Chat)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.MessageCreated -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.MessageUpdated -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.MessageDeleted -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.MessageDeliveryChanged ->
                                payload.sessionId.isEmpty() || payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.ChatUpdated -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.ChatDeleted -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.ApprovalUpdated -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.ChatTurnFailed -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope in setOf("all", "messages", "sessions") &&
                                    (payload.sessionId == null || payload.sessionId.equals(sessionId, ignoreCase = true))
                            else -> false
                        }
                    },
                ).collect { snap ->
                    outboxIdsByMessageId = snap.messages
                        .mapNotNull { msg -> msg.outboxId?.let { msg.id to it } }
                        .toMap()
                    olderCursor = snap.olderCursor
                    mutableHasMoreOlder.value = snap.hasMoreOlder
                    val nextState = snap.toChatState()
                    val lastMsg = nextState.messages.lastOrNull()
                    if (mutableLivePhase.value?.agentSessionId == PENDING_AGENT_SESSION_ID &&
                        lastMsg?.role == "assistant" &&
                        !lastMsg.thinkingOnly
                    ) {
                        mutableLivePhase.value = null
                        mutableLiveThinking.value = null
                        mutableLiveSteps.value = emptyList()
                    }
                    mutableSnapshot.value = nextState
                }
            }
        }
    }

    private fun observeChatEvents() {
        viewModelScope.launch {
            runLogged("chat $sessionId: observe events") {
                driver.observeEvents().collect { item ->
                    val payload = (item as? EventStreamItem.Event)?.envelope?.payload ?: return@collect
                    when (payload) {
                        is DomainEvent.ChatTurnFailed -> {
                            if (payload.sessionId.equals(sessionId, ignoreCase = true)) {
                                mutableLastError.value = payload.error.userMessage
                            }
                        }
                        is DomainEvent.TopicAccessLost -> {
                            if (payload.topic.contains(sessionId, ignoreCase = true)) {
                                mutableAccessLost.value = true
                            }
                        }
                        is DomainEvent.ChatDeleted -> {
                            if (payload.sessionId.equals(sessionId, ignoreCase = true)) {
                                mutableAccessLost.value = true
                            }
                        }
                        else -> Unit
                    }
                }
            }
        }
    }

    private fun observeLiveUpdates() {
        viewModelScope.launch {
            runLogged("chat $sessionId: observe live") {
                driver.observeLive(LiveFilter(sessionId = sessionId)).collect { notif ->
                    when (notif) {
                        is LiveNotification.ChatDelta -> {
                            if (!notif.sessionId.equals(sessionId, ignoreCase = true)) return@collect
                            mutableLastError.value = null
                            val snapDraft = mutableSnapshot.value?.draft
                            mutableLiveDraft.update { current ->
                                val baseText = when {
                                    current != null && current.turnJobId == notif.messageId -> current.text
                                    current == null && snapDraft != null && snapDraft.turnJobId.isEmpty() && snapDraft.text.isNotEmpty() -> snapDraft.text
                                    else -> ""
                                }
                                Draft(
                                    turnJobId = notif.messageId,
                                    text = baseText + notif.delta,
                                    phase = current?.phase ?: snapDraft?.phase,
                                    updatedAt = 0L,
                                )
                            }
                        }
                        is LiveNotification.ChatThinkingDelta -> {
                            if (!notif.sessionId.equals(sessionId, ignoreCase = true)) return@collect
                            mutableLastError.value = null
                            mutableLiveThinking.update { current -> (current ?: "") + notif.delta }
                            if (mutableLivePhase.value == null) {
                                mutableLivePhase.value = AgentActivity(
                                    agentSessionId = "live-${notif.agent.orEmpty()}",
                                    sessionId = sessionId,
                                    agentType = notif.agent.orEmpty(),
                                    phase = "thinking",
                                    detail = null,
                                    updatedAt = 0L,
                                )
                            }
                        }
                        is LiveNotification.ChatPhase -> {
                            if (!notif.sessionId.equals(sessionId, ignoreCase = true)) return@collect
                            val normalized = notif.phase.trim().lowercase()
                            if (normalized.isEmpty() || normalized == "idle" || normalized == "waiting") {
                                mutableLivePhase.value = null
                            } else {
                                val next = AgentActivity(
                                    agentSessionId = "live-${notif.agent.orEmpty()}",
                                    sessionId = sessionId,
                                    agentType = notif.agent.orEmpty(),
                                    phase = notif.phase,
                                    detail = notif.detail,
                                    updatedAt = 0L,
                                    subject = notif.subject,
                                )
                                mutableLivePhase.value = next
                                if (normalized == "calling_tool" || normalized == "running_command") {
                                    mutableLiveSteps.update { current ->
                                        val last = current.lastOrNull()
                                        if (last != null && last.phase == next.phase && last.detail == next.detail && last.subject == next.subject) {
                                            current
                                        } else {
                                            current + next
                                        }
                                    }
                                }
                            }
                        }
                        is LiveNotification.ChatDraftReset -> {
                            if (!notif.sessionId.equals(sessionId, ignoreCase = true)) return@collect
                            mutableLiveDraft.value = null
                            mutableLiveThinking.value = null
                            mutableLiveSteps.value = emptyList()
                            mutableLivePhase.value = null
                        }
                        else -> Unit
                    }
                }
            }
        }
    }

    private fun observeChatTitle() {
        viewModelScope.launch {
            runLogged("chat $sessionId: observe title") {
                driver.observeSnapshot(
                    query = SnapshotQuery.Chats(SessionQueryFilter.All),
                    extract = { data ->
                        (data as? SnapshotData.Chats)?.value?.toSessions()
                            ?.firstOrNull { it.id.equals(sessionId, ignoreCase = true) }
                            ?.title.orEmpty()
                    },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.ChatCreated -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.ChatUpdated -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.ChatDeleted -> payload.sessionId.equals(sessionId, ignoreCase = true)
                            is DomainEvent.SynchronizationCompleted -> payload.scope in setOf("all", "sessions")
                            else -> false
                        }
                    },
                ).collect { mutableTitle.value = it }
            }
        }
    }

    private fun observeModels() {
        viewModelScope.launch {
            runLogged("chat $sessionId: observe models") {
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
                    mutableComposer.update {
                        it.copy(
                            modelLabel = label ?: it.modelLabel,
                            models = buildModelMenuGroups(options, activeKey),
                        )
                    }
                }
            }
        }
    }

    fun selectModel(key: String) {
        selectedModelKey = key
        val options = loadedModelOptions
        val optimisticLabel = options?.groups?.asSequence()?.flatMap { it.models.asSequence() }?.firstOrNull { it.key == key }?.label
        mutableComposer.update {
            it.copy(
                modelLabel = optimisticLabel ?: it.modelLabel,
                models = options?.let { opts -> buildModelMenuGroups(opts, key) } ?: it.models,
                error = null,
            )
        }
        viewModelScope.launch {
            Executor.run(
                context = "chat $sessionId: set model",
                onError = { error, raw ->
                    log("chat $sessionId: set model failed: $raw")
                    mutableComposer.update { it.copy(error = MODEL_CHANGE_FAILED) }
                    errorCenter?.report(error) { selectModel(key) }
                },
            ) {
                val outcome = driver.execute(CoreCommand.SetChatModel(sessionId = sessionId, modelId = key))
                val chosen = (outcome.result as? CommandResultData.Payload)?.value?.let { elem ->
                    runCatching { SnapshotJson.decodeFromJsonElement<ModelChoiceDto>(elem) }.getOrNull()
                }
                val resolvedKey = chosen?.key ?: key
                selectedModelKey = resolvedKey
                mutableComposer.update {
                    it.copy(
                        modelLabel = chosen?.label ?: it.modelLabel,
                        models = options?.let { opts -> buildModelMenuGroups(opts, resolvedKey) } ?: it.models,
                    )
                }
            }
        }
    }

    /** Loads the next page of earlier messages when available. */
    fun loadOlder() {
        if (loadingOlder || !mutableHasMoreOlder.value) return
        loadingOlder = true
        val cursor = olderCursor
        viewModelScope.launch {
            try {
                Executor.run(
                    context = "chat $sessionId: load older",
                    onError = { error, raw ->
                        log("chat $sessionId: load older failed: $raw")
                        errorCenter?.report(error) { loadOlder() }
                    },
                ) {
                    driver.execute(CoreCommand.LoadOlderMessages(sessionId = sessionId, beforeCursor = cursor))
                }
            } finally {
                loadingOlder = false
            }
        }
    }

    /** Asks the engine to stop the active turn in this chat. */
    fun stopTurn() {
        mutableLivePhase.value = null
        mutableLiveDraft.value = null
        mutableLiveThinking.value = null
        mutableLiveSteps.value = emptyList()
        viewModelScope.launch {
            Executor.run(
                context = "chat $sessionId: stop turn",
                onError = { error, raw ->
                    log("chat $sessionId: stop turn failed: $raw")
                    errorCenter?.report(error)
                },
            ) {
                driver.execute(CoreCommand.StopChatTurn(sessionId))
            }
        }
    }

    /** Files picked in the system's picker: each uploads now. */
    fun attach(files: List<PickedFile>) {
        uploads.add(files)
    }

    fun retryFile(key: String) {
        uploads.retry(key)
    }

    fun removeFile(key: String) {
        uploads.remove(key)
    }

    /** Marks whether this chat is currently in the foreground. */
    fun setForeground(foreground: Boolean) {
        isForeground = foreground
        viewModelScope.launch {
            runLogged("chat $sessionId: set foreground") {
                driver.execute(CoreCommand.SetForegroundChat(if (foreground) sessionId else null))
            }
        }
    }

    /** The chat is on screen: its replies are not unread nor popped up. */
    fun onVisible() {
        setForeground(true)
        viewModelScope.launch {
            runLogged("chat: mark read") {
                driver.execute(CoreCommand.MarkChatAsRead(sessionId))
            }
        }
    }

    fun onHidden() {
        setForeground(false)
    }

    private val mutableApprovals = MutableStateFlow<Map<String, ApprovalState>>(emptyMap())

    /** Decisions in flight or refused, by the approval card's message id; a card with no entry is untouched. */
    val approvals: StateFlow<Map<String, ApprovalState>> = mutableApprovals.asStateFlow()

    fun resolveApproval(messageId: String, approve: Boolean, remember: Boolean) {
        val current = mutableApprovals.value[messageId]
        if (current?.sending == true || current?.sent == true || current?.expired == true) return
        setApproval(messageId, ApprovalState(sending = true))
        viewModelScope.launch {
            val outcome = Executor.run(
                context = "chat: approval",
                onError = { error, raw ->
                    log("chat: approval failed: $raw")
                    setApproval(messageId, ApprovalState(error = APPROVAL_FAILED))
                    errorCenter?.report(error) { resolveApproval(messageId, approve, remember) }
                },
            ) {
                try {
                    driver.execute(
                        CoreCommand.ApproveToolCall(
                            sessionId = sessionId,
                            approvalId = messageId,
                            approved = approve,
                        ),
                    )
                    ApprovalOutcome.Sent
                } catch (e: CoreDriverException) {
                    if (e.error is CoreError.ConflictError) ApprovalOutcome.Expired else throw e
                }
            } ?: return@launch
            setApproval(
                messageId,
                when (outcome) {
                    ApprovalOutcome.Sent -> ApprovalState(sent = true)
                    ApprovalOutcome.Expired -> ApprovalState(expired = true)
                },
            )
        }
    }

    private fun setApproval(messageId: String, state: ApprovalState) {
        mutableApprovals.update { it + (messageId to state) }
    }

    private val mutableFeedback = MutableStateFlow<Map<String, ReplyFeedbackState>>(emptyMap())

    /** Each reply's feedback beyond its stored rating (the "what went wrong" form, the thanks), by message id. */
    val feedback: StateFlow<Map<String, ReplyFeedbackState>> = mutableFeedback.asStateFlow()

    private fun setFeedback(messageId: String, change: (ReplyFeedbackState) -> ReplyFeedbackState) {
        mutableFeedback.update { it + (messageId to change(it[messageId] ?: ReplyFeedbackState())) }
    }

    /** Rates a reply, or takes the rating back with null; a thumbs-down then asks what went wrong. */
    fun rate(messageId: String, rating: String?) {
        setFeedback(messageId) { ReplyFeedbackState(dislikeOpen = rating == RATING_DOWN) }
        replyAction(FEEDBACK_FAILED) {
            driver.execute(CoreCommand.SetMessageFeedback(sessionId = sessionId, messageId = messageId, rating = rating))
        }
    }

    fun closeDislike(messageId: String) = setFeedback(messageId) { it.copy(dislikeOpen = false) }

    fun sendDislike(messageId: String, dislike: Dislike) {
        setFeedback(messageId) { it.copy(sending = true) }
        viewModelScope.launch {
            val sent = attemptOr(FEEDBACK_FAILED) {
                driver.execute(
                    CoreCommand.SetMessageFeedback(
                        sessionId = sessionId,
                        messageId = messageId,
                        rating = RATING_DOWN,
                        note = dislike.note.ifEmpty { null },
                    ),
                )
            }
            setFeedback(messageId) { if (sent) ReplyFeedbackState(sentWithChat = dislike.includeChat) else it.copy(sending = false) }
        }
    }

    fun deleteReply(messageId: String) = replyAction(DELETE_FAILED) {
        driver.execute(CoreCommand.DeleteMessage(sessionId = sessionId, messageId = messageId))
    }

    fun regenerate(messageId: String, style: RegenerateStyle) = replyAction(REGENERATE_FAILED) {
        driver.execute(
            CoreCommand.RegenerateMessage(
                sessionId = sessionId,
                messageId = messageId,
                style = style.toDriverStyle(),
            ),
        )
    }

    /** Makes a link to the reply and hands it to [deliver] (the share sheet, or the clipboard). */
    fun shareReply(messageId: String, deliver: (String?) -> Unit) {
        viewModelScope.launch {
            var link: String? = null
            attemptOr(SHARE_FAILED) {
                val outcome = driver.execute(CoreCommand.CreateShareLink(sessionId = sessionId, messageId = messageId))
                link = (outcome.result as? CommandResultData.ShareLink)?.url
            }
            deliver(link)
        }
    }

    private fun replyAction(failure: String, action: suspend () -> Unit) {
        viewModelScope.launch { attemptOr(failure, action) }
    }

    /** Runs [action]; a failure shows [failure] over the composer. Returns whether it worked. */
    private suspend fun attemptOr(failure: String, action: suspend () -> Unit): Boolean {
        mutableComposer.value = mutableComposer.value.copy(error = null)
        return Executor.run(
            context = "chat: reply action",
            onError = { error, raw ->
                log("chat: reply action failed: $raw")
                mutableComposer.value = mutableComposer.value.copy(error = failure)
                errorCenter?.report(error)
            },
        ) {
            action()
        } != null
    }

    /** Sends a message that wasn't sent again. */
    fun retrySend(messageId: String) = outboxAction(messageId, MESSAGE_RETRY_FAILED) { id ->
        driver.execute(CoreCommand.RetryOutboxMessage(outboxId = outboxIdsByMessageId[id] ?: id))
    }

    /** Drops a message that wasn't sent. */
    fun discardSend(messageId: String) = outboxAction(messageId, MESSAGE_DISCARD_FAILED) { id ->
        driver.execute(CoreCommand.DiscardOutboxMessage(outboxId = outboxIdsByMessageId[id] ?: id))
    }

    private fun outboxAction(messageId: String, failure: String, action: suspend (String) -> Unit) {
        mutableComposer.value = mutableComposer.value.copy(error = null)
        viewModelScope.launch {
            Executor.run(
                context = "chat: outbox action",
                onError = { error, raw ->
                    log("chat: outbox action failed: $raw")
                    mutableComposer.value = mutableComposer.value.copy(error = failure)
                    errorCenter?.report(error)
                },
            ) {
                action(messageId)
            }
        }
    }

    fun onDraftChange(value: String) {
        mutableComposer.value = mutableComposer.value.copy(draft = value, error = null)
    }

    /** Puts a suggestion in the composer (the person still sends it). */
    fun useSuggestion(text: String) = onDraftChange(text)

    /**
     * Sends an answer a view gave for the person (a picked suggestion, decision, form or questions answers) as their
     * message. The composer's draft is left alone.
     */
    fun sendAnswer(text: String) {
        val answer = text.trim()
        if (answer.isEmpty()) return
        mutableComposer.value = mutableComposer.value.copy(sending = true, error = null)
        mutableLastError.value = null
        mutableLiveThinking.value = null
        mutableLiveSteps.value = emptyList()
        mutableLivePhase.value = pendingThinkingActivity()
        viewModelScope.launch {
            val ok = Executor.run(
                context = "chat: send answer",
                onError = { error, raw ->
                    log("chat: sending an answer failed: $raw")
                    if (mutableLivePhase.value?.agentSessionId == PENDING_AGENT_SESSION_ID) {
                        mutableLivePhase.value = null
                    }
                    mutableComposer.value = mutableComposer.value.copy(sending = false, error = MESSAGE_SEND_FAILED)
                    errorCenter?.report(error) { sendAnswer(text) }
                },
            ) {
                driver.execute(CoreCommand.SendMessage(sessionId = sessionId, text = answer))
            } != null
            if (ok) mutableComposer.value = mutableComposer.value.copy(sending = false)
        }
    }

    /** Sends the draft with the ready files' tags after it; nothing goes while a file is uploading, failed or refused. */
    fun send() {
        val current = mutableComposer.value
        if (current.sending || blockedReason(uploads.chips.value) != null) return
        val text = uploads.message(current.draft)
        if (text.isEmpty()) return
        // The files in this message stay put (no Remove) until it went or failed.
        val keys = uploads.hold()
        mutableComposer.value = current.copy(sending = true, error = null)
        mutableLastError.value = null
        mutableLiveThinking.value = null
        mutableLiveSteps.value = emptyList()
        mutableLivePhase.value = pendingThinkingActivity()
        viewModelScope.launch {
            try {
                Executor.run(
                    context = "chat: send",
                    onError = { error, raw ->
                        log("chat: send failed: $raw")
                        if (mutableLivePhase.value?.agentSessionId == PENDING_AGENT_SESSION_ID) {
                            mutableLivePhase.value = null
                        }
                        mutableComposer.value = mutableComposer.value.copy(sending = false, error = MESSAGE_SEND_FAILED)
                        errorCenter?.report(error) { send() }
                    },
                ) {
                    driver.execute(CoreCommand.SendMessage(sessionId = sessionId, text = text))
                    uploads.sent(keys)
                    mutableComposer.value = mutableComposer.value.copy(draft = "", sending = false)
                }
            } finally {
                uploads.release(keys)
            }
        }
    }

    private fun pendingThinkingActivity(): AgentActivity = AgentActivity(
        agentSessionId = PENDING_AGENT_SESSION_ID,
        sessionId = sessionId,
        agentType = "chitchat",
        phase = "thinking",
        detail = null,
        updatedAt = 0L,
    )

    private suspend fun runLogged(context: String, block: suspend () -> Unit) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            log("$context failed: ${e.message}")
        }
    }

    override fun onCleared() {
        super.onCleared()
        val wasForeground = isForeground
        isForeground = false
        CoroutineScope(Dispatchers.Default).launch {
            try {
                driver.execute(CoreCommand.UnbindChat(sessionId))
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("chat $sessionId: unbind failed: ${e.message}")
            }
            if (wasForeground) {
                try {
                    driver.execute(CoreCommand.SetForegroundChat(null))
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    log("chat $sessionId: clear foreground failed: ${e.message}")
                }
            }
        }
    }
}

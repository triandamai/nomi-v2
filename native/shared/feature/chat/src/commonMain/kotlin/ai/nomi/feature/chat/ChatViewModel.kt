package ai.nomi.feature.chat

import ai.nomi.core.STATE_STOP_TIMEOUT_MS
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppErrorHandler
import ai.nomi.data.ApprovalOutcome
import ai.nomi.data.ChatRepository
import ai.nomi.data.ChatState
import ai.nomi.data.ForegroundChat
import ai.nomi.data.ListenerHandle
import ai.nomi.data.ModelsRepository
import ai.nomi.data.SessionRepository
import ai.nomi.designsystem.ds.thread.ModelMenuGroup
import ai.nomi.designsystem.ds.thread.ModelMenuOption
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.ComposerUploads
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.blockedReason
import ai.nomi.network.AttachmentsApi
import ai.nomi.network.ModelOptionsDto
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private const val MESSAGE_SEND_FAILED = "Couldn't send. Check your connection and try again."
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
    private val chats: ChatRepository,
    private val sessions: SessionRepository,
    private val foreground: ForegroundChat,
    /** Where picked files upload; null leaves the composer without Attach. */
    attachments: AttachmentsApi? = null,
    private val modelsRepo: ModelsRepository? = null,
    private val log: (String) -> Unit = {},
    private val errorCenter: AppErrorCenter? = null,
) : ViewModel() {
    private val binding: ListenerHandle = chats.bind(sessionId)
    private var loadedModelOptions: ModelOptionsDto? = null

    /** Null until the store's first read. */
    val chat: StateFlow<ChatState?> =
        chats.observe(sessionId).stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), null)

    /** The chat's name, empty until the server names it. */
    val title: StateFlow<String> = sessions.observeAll()
        .map { all -> all.firstOrNull { it.id == sessionId }?.title.orEmpty() }
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STATE_STOP_TIMEOUT_MS), "")

    private val mutableComposer = MutableStateFlow(ChatComposerState())

    init {
        if (modelsRepo != null) {
            viewModelScope.launch {
                val options = modelsRepo.options().getOrNull() ?: return@launch
                loadedModelOptions = options
                val current = modelsRepo.chatModel(sessionId).getOrNull() ?: options.current
                val groups = buildModelMenuGroups(options, current?.key)
                mutableComposer.update { it.copy(modelLabel = current?.label, models = groups) }
            }
        }
    }

    fun selectModel(key: String) {
        val repo = modelsRepo ?: return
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
            repo.setChatModel(sessionId, key)
                .onSuccess { chosen ->
                    val resolvedKey = chosen?.key ?: key
                    mutableComposer.update {
                        it.copy(
                            modelLabel = chosen?.label ?: it.modelLabel,
                            models = options?.let { opts -> buildModelMenuGroups(opts, resolvedKey) } ?: it.models,
                        )
                    }
                }
                .onFailure { e ->
                    AppErrorHandler.handle(e, context = "chat $sessionId: set model") { error, raw ->
                        log("chat $sessionId: set model failed: $raw")
                        mutableComposer.update { it.copy(error = MODEL_CHANGE_FAILED) }
                        errorCenter?.report(error) { selectModel(key) }
                    }
                }
        }
    }

    private val uploads: ComposerUploads? = attachments?.let { ComposerUploads(viewModelScope, it, log) }

    /** Whether the composer offers Attach. */
    val canAttach: Boolean get() = uploads != null

    val composer: StateFlow<ChatComposerState> = uploads
        ?.let { files ->
            combine(mutableComposer, files.chips, files.removedLine) { composer, chips, note -> composer.copy(files = chips, filesNote = note) }
                .stateIn(viewModelScope, SharingStarted.Eagerly, mutableComposer.value)
        }
        ?: mutableComposer.asStateFlow()

    /** Files picked in the system's picker: each uploads now. */
    fun attach(files: List<PickedFile>) {
        uploads?.add(files)
    }

    fun retryFile(key: String) {
        uploads?.retry(key)
    }

    fun removeFile(key: String) {
        uploads?.remove(key)
    }

    /** The chat is on screen: its replies are not unread nor popped up. */
    fun onVisible() {
        foreground.enter(sessionId)
        viewModelScope.launch {
            AppErrorHandler.run(
                context = "chat: mark read",
                onError = { _, raw -> log("chat: mark read failed: $raw") },
            ) {
                sessions.markRead(sessionId)
            }
        }
    }

    fun onHidden() = foreground.leave(sessionId)

    private val mutableApprovals = MutableStateFlow<Map<String, ApprovalState>>(emptyMap())

    /** Decisions in flight or refused, by the approval card's message id; a card with no entry is untouched. */
    val approvals: StateFlow<Map<String, ApprovalState>> = mutableApprovals.asStateFlow()

    fun resolveApproval(messageId: String, approve: Boolean, remember: Boolean) {
        val current = mutableApprovals.value[messageId]
        if (current?.sending == true || current?.sent == true || current?.expired == true) return
        setApproval(messageId, ApprovalState(sending = true))
        viewModelScope.launch {
            val outcome = AppErrorHandler.run(
                context = "chat: approval",
                onError = { error, raw ->
                    log("chat: approval failed: $raw")
                    setApproval(messageId, ApprovalState(error = APPROVAL_FAILED))
                    errorCenter?.report(error) { resolveApproval(messageId, approve, remember) }
                },
            ) {
                chats.submitApproval(sessionId, messageId, approve, remember)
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
        replyAction(FEEDBACK_FAILED) { chats.rate(sessionId, messageId, rating) }
    }

    fun closeDislike(messageId: String) = setFeedback(messageId) { it.copy(dislikeOpen = false) }

    fun sendDislike(messageId: String, dislike: Dislike) {
        setFeedback(messageId) { it.copy(sending = true) }
        viewModelScope.launch {
            val sent = attemptOr(FEEDBACK_FAILED) {
                chats.rate(sessionId, messageId, RATING_DOWN, dislike.reasons.map { it.wire }, dislike.note.ifEmpty { null }, dislike.includeChat)
            }
            setFeedback(messageId) { if (sent) ReplyFeedbackState(sentWithChat = dislike.includeChat) else it.copy(sending = false) }
        }
    }

    fun deleteReply(messageId: String) = replyAction(DELETE_FAILED) { chats.delete(sessionId, messageId) }

    fun regenerate(messageId: String, style: RegenerateStyle) = replyAction(REGENERATE_FAILED) { chats.regenerate(sessionId, messageId, style.wire) }

    /** Makes a link to the reply and hands it to [deliver] (the share sheet, or the clipboard). */
    fun shareReply(messageId: String, deliver: (String?) -> Unit) {
        viewModelScope.launch {
            var link: String? = null
            attemptOr(SHARE_FAILED) { link = chats.shareLink(sessionId, messageId) }
            deliver(link)
        }
    }

    private fun replyAction(failure: String, action: suspend () -> Unit) {
        viewModelScope.launch { attemptOr(failure, action) }
    }

    /** Runs [action]; a failure shows [failure] over the composer. Returns whether it worked. */
    private suspend fun attemptOr(failure: String, action: suspend () -> Unit): Boolean {
        mutableComposer.value = mutableComposer.value.copy(error = null)
        return AppErrorHandler.run(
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
    fun retrySend(messageId: String) = outboxAction(messageId, MESSAGE_RETRY_FAILED) { chats.retrySend(it) }

    /** Drops a message that wasn't sent. */
    fun discardSend(messageId: String) = outboxAction(messageId, MESSAGE_DISCARD_FAILED) { chats.discardSend(it) }

    private fun outboxAction(messageId: String, failure: String, action: suspend (String) -> Boolean) {
        mutableComposer.value = mutableComposer.value.copy(error = null)
        viewModelScope.launch {
            AppErrorHandler.run(
                context = "chat: outbox action",
                onError = { error, raw ->
                    log("chat: outbox action failed: $raw")
                    mutableComposer.value = mutableComposer.value.copy(error = failure)
                    errorCenter?.report(error)
                },
            ) {
                // False: it was delivered or removed meanwhile, and the thread already shows that.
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
        viewModelScope.launch {
            val ok = AppErrorHandler.run(
                context = "chat: send answer",
                onError = { error, raw ->
                    log("chat: sending an answer failed: $raw")
                    mutableComposer.value = mutableComposer.value.copy(sending = false, error = MESSAGE_SEND_FAILED)
                    errorCenter?.report(error) { sendAnswer(text) }
                },
            ) {
                chats.send(sessionId, answer)
            } != null
            if (ok) mutableComposer.value = mutableComposer.value.copy(sending = false)
        }
    }

    /** Sends the draft with the ready files' tags after it; nothing goes while a file is uploading, failed or refused. */
    fun send() {
        val current = mutableComposer.value
        if (current.sending || blockedReason(uploads?.chips?.value.orEmpty()) != null) return
        val text = uploads?.message(current.draft) ?: current.draft.trim()
        if (text.isEmpty()) return
        // The files in this message stay put (no Remove) until it went or failed.
        val keys = uploads?.hold().orEmpty()
        mutableComposer.value = current.copy(sending = true, error = null)
        viewModelScope.launch {
            try {
                AppErrorHandler.run(
                    context = "chat: send",
                    onError = { error, raw ->
                        log("chat: send failed: $raw")
                        mutableComposer.value = mutableComposer.value.copy(sending = false, error = MESSAGE_SEND_FAILED)
                        errorCenter?.report(error) { send() }
                    },
                ) {
                    chats.send(sessionId, text)
                    uploads?.sent(keys)
                    mutableComposer.value = mutableComposer.value.copy(draft = "", sending = false)
                }
            } finally {
                uploads?.release(keys)
            }
        }
    }

    override fun onCleared() {
        binding.remove()
        foreground.leave(sessionId)
    }
}

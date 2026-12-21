package ai.nomi.feature.files

import ai.nomi.core.fill
import ai.nomi.data.SnapshotJson
import ai.nomi.data.UploadedAttachmentDto
import ai.nomi.data.toUploadedAttachment
import ai.nomi.designsystem.ds.thread.formatFileSize
import ai.nomi.driver.AttachmentScope
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandOutcome
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.StagedAttachment
import ai.nomi.driver.StagedAttachmentState
import ai.nomi.driver.newCommandId
import ai.nomi.driver.observeSnapshot
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlin.io.encoding.Base64
import kotlin.io.encoding.ExperimentalEncodingApi

private const val NO_EXTENSION = 0
private const val ONE_FILE = 1
private const val PARAGRAPH = "\n\n"

private const val UPLOAD_FAILED = "Upload failed · %s"
private const val REASON_CONNECTION_LOST = "connection lost"
private const val REASON_SERVER_ERROR = "server error"
private const val REASON_STORAGE_FULL = "storage full"
private const val REASON_TOO_LARGE = "too large"

private const val REJECTED = "%s files can’t be read"
private const val REJECTED_PLAIN = "This file can’t be read"

private const val UPLOADING = "Uploading · %s"
private const val UPLOADING_AGAIN = "Uploading again · %s"

private const val HINT_FAILED_ONE = "1 file didn’t upload. Retry or remove it to send."
private const val HINT_FAILED_MANY = "%d files didn’t upload. Retry or remove them to send."
private const val HINT_REJECTED = "Remove %s to send."

private const val REMOVED_ONE = "%s removed · 1 file ready"
private const val REMOVED_MANY = "%s removed · %d files ready"
private const val REMOVED_NONE = "%s removed"

/** A file the person picked: read only when it is uploaded (and again on Retry if not yet staged). [mime] is empty when unknown. */
class PickedFile(val name: String, val mime: String, val size: Long, val read: suspend () -> ByteArray)

enum class UploadStatus { Uploading, Ready, Failed, Rejected }

/** Why an upload didn't make it; [Rejected] is the backend refusing that kind of file. */
enum class UploadFailure { ConnectionLost, StorageFull, TooLarge, ServerError, Rejected }

/** One file in the composer. [again] is an upload restarted after a failure; [uploaded] is the backend's file once ready. */
data class ComposerUpload(
    val key: String,
    val name: String,
    val size: Long,
    val status: UploadStatus,
    val failure: UploadFailure? = null,
    val again: Boolean = false,
    val uploaded: UploadedAttachmentDto? = null,
)

/** Why Send is off, the one to fix first. */
sealed interface Blocked {
    data class Rejected(val name: String) : Blocked
    data class Failed(val count: Int) : Blocked
    data object Uploading : Blocked
}

/** Why Send is off for these files; null when every file is ready. */
fun blockedReason(chips: List<ComposerUpload>): Blocked? {
    chips.firstOrNull { it.status == UploadStatus.Rejected }?.let { return Blocked.Rejected(it.name) }
    val failed = chips.count { it.status == UploadStatus.Failed }
    if (failed > 0) return Blocked.Failed(failed)
    if (chips.any { it.status == UploadStatus.Uploading }) return Blocked.Uploading
    return null
}

/** The line under the composer that says why Send is off; null while files are only uploading (Send just waits). */
fun blockedLine(blocked: Blocked?): String? = when (blocked) {
    is Blocked.Rejected -> HINT_REJECTED.fill(blocked.name)
    is Blocked.Failed -> if (blocked.count == ONE_FILE) HINT_FAILED_ONE else HINT_FAILED_MANY.fill(blocked.count)
    Blocked.Uploading, null -> null
}

/** Maps a typed engine [CoreError] to the composer chip failure state. */
fun uploadFailure(error: CoreError): UploadFailure = when (error) {
    is CoreError.StorageLimitError -> if (error.quotaExceeded) UploadFailure.StorageFull else UploadFailure.TooLarge
    is CoreError.ValidationError -> UploadFailure.Rejected
    is CoreError.NetworkError -> UploadFailure.ConnectionLost
    else -> UploadFailure.ServerError
}

/** Maps a thrown exception from file reading or driver dispatch to the composer chip failure state. */
fun uploadFailure(error: Exception): UploadFailure = when (error) {
    is CoreDriverException -> uploadFailure(error.error)
    else -> UploadFailure.ConnectionLost
}

private fun extensionOf(name: String): String {
    val dot = name.lastIndexOf('.')
    return if (dot > NO_EXTENSION) name.substring(dot).lowercase() else ""
}

private fun kindLabel(name: String, kind: String): String = extensionOf(name).drop(1).ifEmpty { kind }.uppercase()

private fun reason(failure: UploadFailure?): String = when (failure) {
    UploadFailure.ConnectionLost -> REASON_CONNECTION_LOST
    UploadFailure.StorageFull -> REASON_STORAGE_FULL
    UploadFailure.TooLarge -> REASON_TOO_LARGE
    UploadFailure.ServerError, UploadFailure.Rejected, null -> REASON_SERVER_ERROR
}

/** What a chip says under the file's name. */
fun chipDetail(chip: ComposerUpload): String = when (chip.status) {
    UploadStatus.Uploading -> (if (chip.again) UPLOADING_AGAIN else UPLOADING).fill(formatFileSize(chip.size))
    UploadStatus.Failed -> UPLOAD_FAILED.fill(reason(chip.failure))
    UploadStatus.Rejected -> extensionOf(chip.name).let { if (it.isEmpty()) REJECTED_PLAIN else REJECTED.fill(it) }
    UploadStatus.Ready -> "${kindLabel(chip.name, chip.uploaded?.kind.orEmpty())} · ${formatFileSize(chip.uploaded?.size ?: chip.size)}"
}

/** The typed text followed by each file's reference tag. */
fun composeMessage(text: String, references: List<String>): String =
    (listOf(text.trim()) + references).filter { it.isNotEmpty() }.joinToString(PARAGRAPH)

private fun StagedAttachment.toComposerUpload(key: String = localId): ComposerUpload = when (state) {
    StagedAttachmentState.Uploading -> ComposerUpload(
        key = key,
        name = filename,
        size = byteLen,
        status = UploadStatus.Uploading,
    )
    StagedAttachmentState.Ready -> ComposerUpload(
        key = key,
        name = filename,
        size = byteLen,
        status = UploadStatus.Ready,
        uploaded = toUploadedAttachment(),
    )
    StagedAttachmentState.Failed -> {
        val mappedFailure = error?.let(::uploadFailure) ?: UploadFailure.ServerError
        val mappedStatus = if (mappedFailure == UploadFailure.Rejected) UploadStatus.Rejected else UploadStatus.Failed
        ComposerUpload(
            key = key,
            name = filename,
            size = byteLen,
            status = mappedStatus,
            failure = mappedFailure,
        )
    }
}

/**
 * The files in one composer, staged and uploaded through [driver] for [attachmentScope] in [scope].
 * Call from the main thread.
 */
class ComposerUploads(
    private val scope: CoroutineScope,
    private val driver: ChatCoreDriver,
    private val attachmentScope: AttachmentScope,
    private val log: (String) -> Unit = {},
) {
    private val scopeKey: String = when (attachmentScope) {
        AttachmentScope.Home -> "home"
        is AttachmentScope.Chat -> "chat:${attachmentScope.sessionId.lowercase()}"
    }

    private val mutableChips = MutableStateFlow<List<ComposerUpload>>(emptyList())
    val chips: StateFlow<List<ComposerUpload>> = mutableChips.asStateFlow()

    private val mutableRemoved = MutableStateFlow<String?>(null)

    /** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it is taken out. */
    val removedLine: StateFlow<String?> = mutableRemoved.asStateFlow()

    private val files = mutableMapOf<String, PickedFile>()
    private val inFlight = mutableSetOf<String>()
    private val localToEngineKey = mutableMapOf<String, String>()
    private val engineToLocalKey = mutableMapOf<String, String>()
    private val stagedKeys = mutableSetOf<String>()

    /** Keys taken out while their upload command is still running, so the engine entry is removed once it lands. */
    private val dropped = mutableSetOf<String>()

    /** Keys and engine IDs already removed or sent, ignored if a delayed snapshot event arrives. */
    private val dismissed = mutableSetOf<String>()

    /** Files in a message being sent: they can't be taken out until it went or failed. */
    private val outgoing = mutableSetOf<String>()

    init {
        scope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Attachments(scopeKey),
                    extract = { (it as? SnapshotData.Attachments)?.value },
                    shouldRefresh = { env ->
                        val payload = env.payload
                        payload is DomainEvent.AttachmentStateChanged &&
                            payload.scope.equals(scopeKey, ignoreCase = true)
                    },
                ).collect(::reconcile)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("composer: attachment observer failed: $e")
            }
        }
    }

    /** Files picked: each starts staging through the driver now. */
    fun add(picked: List<PickedFile>) {
        if (picked.isEmpty()) return
        mutableRemoved.value = null
        picked.forEach { file ->
            val key = newCommandId()
            files[key] = file
            mutableChips.update { it + ComposerUpload(key, file.name, file.size, UploadStatus.Uploading) }
            upload(key)
        }
    }

    /** Sends a failed file again: retries the staged upload if the engine holds it, else stages it again from the file. */
    fun retry(key: String) {
        if (mutableChips.value.none { it.key == key && it.status == UploadStatus.Failed }) return
        set(key) { it.copy(status = UploadStatus.Uploading, failure = null, again = true) }
        val engineLocalId = localToEngineKey[key]
        if (engineLocalId != null && engineLocalId in stagedKeys) {
            retryStaged(key, engineLocalId)
        } else {
            upload(key)
        }
    }

    /** Takes a file out: an in-flight upload is removed once it lands, a staged one is removed via the driver, a local failure dropped. */
    fun remove(key: String) {
        if (key in outgoing) return
        val chip = mutableChips.value.firstOrNull { it.key == key } ?: return
        dismissed += key
        val engineLocalId = localToEngineKey[key]
        if (engineLocalId != null) dismissed += engineLocalId
        val wasInFlight = inFlight.remove(key)
        if (wasInFlight) dropped += key
        files.remove(key)
        mutableChips.update { all -> all.filterNot { it.key == key } }
        if (!wasInFlight && ((engineLocalId != null && engineLocalId in stagedKeys) || chip.uploaded != null)) {
            val targetId = engineLocalId ?: key
            stagedKeys.remove(targetId)
            scope.launch {
                quietly("remove $targetId") {
                    driver.execute(CoreCommand.RemoveAttachment(attachmentScope, targetId))
                }
            }
        }
        if (chip.status == UploadStatus.Failed || chip.status == UploadStatus.Rejected) {
            val ready = mutableChips.value.count { it.status == UploadStatus.Ready }
            mutableRemoved.value = when (ready) {
                0 -> REMOVED_NONE.fill(chip.name)
                ONE_FILE -> REMOVED_ONE.fill(chip.name)
                else -> REMOVED_MANY.fill(chip.name, ready)
            }
        }
    }

    /** Staged local IDs of ready files, passed as `attachmentIds` in [CoreCommand.SendMessage]. */
    fun readyAttachmentIds(): List<String> =
        mutableChips.value
            .filter { it.status == UploadStatus.Ready }
            .map { localToEngineKey[it.key] ?: it.key }

    /** The message as it goes: [text], then each ready file's tag. */
    fun message(text: String): String =
        composeMessage(text, mutableChips.value.mapNotNull { chip -> chip.uploaded?.takeIf { chip.status == UploadStatus.Ready }?.reference })

    /** The ready files a message is about to carry: held (Remove does nothing) until [sent] or [release]. */
    fun hold(): Set<String> {
        val keys = mutableChips.value.filter { it.status == UploadStatus.Ready }.map { it.key }.toSet()
        outgoing += keys
        return keys
    }

    /** The message didn't go: its files are the composer's again. */
    fun release(keys: Set<String>) {
        outgoing -= keys
    }

    /** These files went with a message: they belong to it now, so they leave the composer and are not discarded. */
    fun sent(keys: Set<String>) {
        outgoing -= keys
        if (keys.isEmpty()) return
        val hadStaged = keys.any { key -> (localToEngineKey[key] ?: key) in stagedKeys }
        keys.forEach { key ->
            dismissed += key
            localToEngineKey[key]?.let { engineId ->
                dismissed += engineId
                stagedKeys.remove(engineId)
            }
            files.remove(key)
        }
        mutableChips.update { all -> all.filterNot { it.key in keys } }
        mutableRemoved.value = null
        if (mutableChips.value.isEmpty() && hadStaged) {
            scope.launch {
                quietly("clear attachments") {
                    driver.execute(CoreCommand.ClearAttachments(attachmentScope))
                }
            }
        }
    }

    private fun reconcile(staged: List<StagedAttachment>) {
        val liveIds = staged.map { it.localId }.toSet()
        val byLocalKey = mutableMapOf<String, ComposerUpload>()
        staged.forEach { item ->
            if (item.localId in dismissed) return@forEach
            val existingLocalKey = engineToLocalKey[item.localId]
            if (existingLocalKey != null && existingLocalKey in dismissed) return@forEach
            if (existingLocalKey == null && inFlight.any { it !in localToEngineKey && files[it]?.name == item.filename }) {
                return@forEach
            }
            val localKey = existingLocalKey ?: item.localId
            localToEngineKey[localKey] = item.localId
            engineToLocalKey[item.localId] = localKey
            stagedKeys += item.localId
            byLocalKey[localKey] = item.toComposerUpload(localKey)
        }
        val staleEngineIds = stagedKeys.filter { it !in liveIds }
        val staleLocalKeys = staleEngineIds.mapNotNull { engineId ->
            val localKey = engineToLocalKey[engineId] ?: engineId
            if (localKey in inFlight) null else localKey
        }.toSet()
        staleEngineIds.forEach { engineId ->
            val localKey = engineToLocalKey[engineId] ?: engineId
            if (localKey !in inFlight) stagedKeys.remove(engineId)
        }
        mutableChips.update { current ->
            val updated = current.mapNotNull { chip ->
                if (chip.key in staleLocalKeys) return@mapNotNull null
                if (chip.key in inFlight) return@mapNotNull chip
                byLocalKey.remove(chip.key) ?: chip
            }
            updated + byLocalKey.values
        }
    }

    private fun set(key: String, change: (ComposerUpload) -> ComposerUpload) {
        mutableChips.update { all -> all.map { if (it.key == key) change(it) else it } }
    }

    @OptIn(ExperimentalEncodingApi::class)
    private fun upload(key: String) {
        val file = files[key] ?: return
        inFlight += key
        scope.launch {
            try {
                val outcome = try {
                    val bytes = file.read()
                    val byteLen = if (file.size > 0L) file.size else bytes.size.toLong()
                    Result.success(
                        driver.execute(
                            command = CoreCommand.StageAttachment(
                                scope = attachmentScope,
                                filename = file.name,
                                mimeType = file.mime,
                                byteLen = byteLen,
                                bytesBase64 = Base64.encode(bytes),
                            ),
                            commandId = key,
                        ),
                    )
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    log("composer: upload of a file failed: $e")
                    Result.failure(e)
                }
                applyOutcome(key, outcome)
            } finally {
                inFlight.remove(key)
            }
        }
    }

    private fun retryStaged(key: String, engineLocalId: String) {
        inFlight += key
        scope.launch {
            try {
                val outcome = try {
                    Result.success(
                        driver.execute(
                            command = CoreCommand.RetryAttachmentUpload(
                                scope = attachmentScope,
                                localId = engineLocalId,
                            ),
                        ),
                    )
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    log("composer: retry of a file failed: $e")
                    Result.failure(e)
                }
                applyOutcome(key, outcome)
            } finally {
                inFlight.remove(key)
            }
        }
    }

    private suspend fun applyOutcome(key: String, outcome: Result<CommandOutcome>) {
        inFlight.remove(key)
        val staged = outcome.getOrNull()?.let(::decodeStaged)
        if (staged != null) {
            localToEngineKey[key] = staged.localId
            engineToLocalKey[staged.localId] = key
            stagedKeys += staged.localId
        }
        if (dropped.remove(key)) {
            val targetId = staged?.localId ?: localToEngineKey[key]?.takeIf { it in stagedKeys }
            if (targetId != null) {
                dismissed += targetId
                stagedKeys.remove(targetId)
                quietly("remove $targetId") {
                    driver.execute(CoreCommand.RemoveAttachment(attachmentScope, targetId))
                }
            }
            return
        }
        if (mutableChips.value.none { it.key == key }) return
        outcome.fold(
            onSuccess = {
                if (staged != null) {
                    mutableChips.update { all ->
                        all.filterNot { it.key == staged.localId && staged.localId != key }
                            .map { if (it.key == key) staged.toComposerUpload(key) else it }
                    }
                }
            },
            onFailure = { error ->
                val failure = uploadFailure(error as Exception)
                val status = if (failure == UploadFailure.Rejected) UploadStatus.Rejected else UploadStatus.Failed
                set(key) { it.copy(status = status, failure = failure) }
            },
        )
    }

    private fun decodeStaged(outcome: CommandOutcome): StagedAttachment? {
        val payload = (outcome.result as? CommandResultData.Payload)?.value ?: return null
        return runCatching {
            SnapshotJson.decodeFromJsonElement(StagedAttachment.serializer(), payload)
        }.getOrNull()
    }

    private suspend fun quietly(what: String, block: suspend () -> Unit) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            log("composer: $what failed: $e")
        }
    }
}

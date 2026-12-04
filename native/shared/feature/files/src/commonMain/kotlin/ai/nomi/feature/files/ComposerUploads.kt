package ai.nomi.feature.files

import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.uiText
import ai.nomi.designsystem.ds.thread.formatFileSize
import ai.nomi.network.ApiException
import ai.nomi.network.AttachmentsApi
import ai.nomi.network.UploadedAttachmentDto
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import ai.nomi.feature.files.resources.Res
import ai.nomi.feature.files.resources.files_again
import ai.nomi.feature.files.resources.files_failed_connection
import ai.nomi.feature.files.resources.files_failed_server
import ai.nomi.feature.files.resources.files_failed_storage
import ai.nomi.feature.files.resources.files_failed_too_large
import ai.nomi.feature.files.resources.files_hint_failed_many
import ai.nomi.feature.files.resources.files_hint_failed_one
import ai.nomi.feature.files.resources.files_hint_rejected
import ai.nomi.feature.files.resources.files_rejected
import ai.nomi.feature.files.resources.files_rejected_plain
import ai.nomi.feature.files.resources.files_removed_many
import ai.nomi.feature.files.resources.files_removed_none
import ai.nomi.feature.files.resources.files_removed_one
import ai.nomi.feature.files.resources.files_uploading

// The composer's files (frontend-new `$lib/chat/uploads.svelte.ts` and `$lib/chat/attachments.ts`, UX contract
// audit-chat-files): each file uploads the moment it's picked: uploading → ready, or failed (the connection, the server,
// storage, too large) or rejected (the backend can't read that kind of file). One failing never stops the others. Retry
// sends the file again from the start; Remove stops an upload still going, deletes one the backend holds (it was never
// sent) and drops a failed one. A message carries the ready files' tags after its text; Send waits while any file is
// uploading, failed or rejected.

private const val HTTP_STORAGE_FULL = 507
private const val HTTP_TOO_LARGE = 413
private const val HTTP_UNSUPPORTED = 415
private const val NO_EXTENSION = 0
private const val ONE_FILE = 1
private const val PARAGRAPH = "\n\n"
private const val BYTES_PER_MB = 1024L * 1024L
private const val VIDEO_MIME_PREFIX = "video/"

/** The backend's default limits (`nomi_attachments::Limits::default`): any file but a video, and a video. */
const val MAX_FILE_BYTES = 10 * BYTES_PER_MB
const val MAX_VIDEO_BYTES = 50 * BYTES_PER_MB

// Copy from frontend-new/messages: files_upload_failed with each files_reason_*, files_rejected(_plain), files_again,
// files_hint_*, files_removed_*. "Uploading · size" is native copy: there is no byte count while the engine uploads.

/** A file the person picked: read only when it is uploaded (and again on Retry). [mime] is empty when unknown. */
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
fun blockedLine(blocked: Blocked?): UiText? = when (blocked) {
    is Blocked.Rejected -> uiText(Res.string.files_hint_rejected, blocked.name)
    is Blocked.Failed -> if (blocked.count == ONE_FILE) uiText(Res.string.files_hint_failed_one) else uiText(Res.string.files_hint_failed_many, blocked.count)
    Blocked.Uploading, null -> null
}

/** Why an upload failed: the backend's status, or the connection when there was none. */
fun uploadFailure(error: Exception): UploadFailure = when ((error as? ApiException)?.status) {
    null -> UploadFailure.ConnectionLost
    HTTP_STORAGE_FULL -> UploadFailure.StorageFull
    HTTP_TOO_LARGE -> UploadFailure.TooLarge
    HTTP_UNSUPPORTED -> UploadFailure.Rejected
    else -> UploadFailure.ServerError
}

/** ".dmg", or "" for a name without one. */
private fun extensionOf(name: String): String {
    val dot = name.lastIndexOf('.')
    return if (dot > NO_EXTENSION) name.substring(dot).lowercase() else ""
}

/** "PDF", "JPG": the extension in capitals, else the kind. */
private fun kindLabel(name: String, kind: String): String = extensionOf(name).drop(1).ifEmpty { kind }.uppercase()

private fun failedLine(failure: UploadFailure?): UiText = uiText(
    when (failure) {
        UploadFailure.ConnectionLost -> Res.string.files_failed_connection
        UploadFailure.StorageFull -> Res.string.files_failed_storage
        UploadFailure.TooLarge -> Res.string.files_failed_too_large
        UploadFailure.ServerError, UploadFailure.Rejected, null -> Res.string.files_failed_server
    },
)

/** What a chip says under the file's name. */
fun chipDetail(chip: ComposerUpload): UiText = when (chip.status) {
    UploadStatus.Uploading -> uiText(if (chip.again) Res.string.files_again else Res.string.files_uploading, formatFileSize(chip.size))
    UploadStatus.Failed -> failedLine(chip.failure)
    UploadStatus.Rejected -> extensionOf(chip.name).let { if (it.isEmpty()) uiText(Res.string.files_rejected_plain) else uiText(Res.string.files_rejected, it) }
    UploadStatus.Ready -> UiText.Raw("${kindLabel(chip.name, chip.uploaded?.kind.orEmpty())} · ${formatFileSize(chip.uploaded?.size ?: chip.size)}")
}

/** The typed text followed by each file's reference tag. */
fun composeMessage(text: String, references: List<String>): String =
    (listOf(text.trim()) + references).filter { it.isNotEmpty() }.joinToString(PARAGRAPH)

/**
 * The files in one composer, uploaded through [api] in [scope] (the view model's): see the file's head. Call from the
 * main thread.
 */
class ComposerUploads(
    private val scope: CoroutineScope,
    private val api: AttachmentsApi,
    private val log: (String) -> Unit = {},
) {
    private val mutableChips = MutableStateFlow<List<ComposerUpload>>(emptyList())
    val chips: StateFlow<List<ComposerUpload>> = mutableChips.asStateFlow()

    private val mutableRemoved = MutableStateFlow<UiText?>(null)

    /** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it is taken out. */
    val removedLine: StateFlow<UiText?> = mutableRemoved.asStateFlow()

    private val files = mutableMapOf<String, PickedFile>()
    private val jobs = mutableMapOf<String, Job>()

    /** Files taken out while their upload was still going: the engine's request runs on, so what it makes is deleted. */
    private val dropped = mutableSetOf<String>()

    /** Files in a message being sent: they can't be taken out until it went or failed. */
    private val outgoing = mutableSetOf<String>()
    private var nextKey = 1

    /** Files picked: each starts uploading now. */
    fun add(picked: List<PickedFile>) {
        if (picked.isEmpty()) return
        mutableRemoved.value = null
        picked.forEach { file ->
            val key = "file-${nextKey++}"
            files[key] = file
            mutableChips.update { it + ComposerUpload(key, file.name, file.size, UploadStatus.Uploading) }
            upload(key)
        }
    }

    /** Sends a failed file again from the start. */
    fun retry(key: String) {
        if (mutableChips.value.none { it.key == key && it.status == UploadStatus.Failed }) return
        set(key) { it.copy(status = UploadStatus.Uploading, failure = null, again = true) }
        upload(key)
    }

    /** Takes a file out: an upload still going is stopped, one the backend holds is deleted there, a failed one dropped. */
    fun remove(key: String) {
        if (key in outgoing) return
        val chip = mutableChips.value.firstOrNull { it.key == key } ?: return
        // The upload isn't cancelled: the engine's request can't be stopped, so its file is deleted once it lands.
        if (jobs.remove(key) != null) dropped += key
        files.remove(key)
        mutableChips.update { all -> all.filterNot { it.key == key } }
        chip.uploaded?.let { uploaded -> scope.launch { quietly("discard ${uploaded.id}") { api.discard(uploaded.id) } } }
        if (chip.status == UploadStatus.Failed || chip.status == UploadStatus.Rejected) {
            val ready = mutableChips.value.count { it.status == UploadStatus.Ready }
            mutableRemoved.value = when (ready) {
                0 -> uiText(Res.string.files_removed_none, chip.name)
                ONE_FILE -> uiText(Res.string.files_removed_one, chip.name)
                else -> uiText(Res.string.files_removed_many, chip.name, ready)
            }
        }
    }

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

    /** These files went with a message: they belong to it now, so they leave the composer and nothing is deleted. */
    fun sent(keys: Set<String>) {
        outgoing -= keys
        if (keys.isEmpty()) return
        keys.forEach { files.remove(it) }
        mutableChips.update { all -> all.filterNot { it.key in keys } }
        mutableRemoved.value = null
    }

    private fun set(key: String, change: (ComposerUpload) -> ComposerUpload) {
        mutableChips.update { all -> all.map { if (it.key == key) change(it) else it } }
    }

    private fun upload(key: String) {
        val file = files[key] ?: return
        // Over the backend's limit: said at once, before the file is read into memory.
        if (file.size > limitFor(file.mime)) {
            set(key) { it.copy(status = UploadStatus.Failed, failure = UploadFailure.TooLarge) }
            return
        }
        jobs[key] = scope.launch {
            val outcome = try {
                Result.success(api.upload(file.name, file.mime, file.read()))
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("composer: upload of a file failed: $e")
                Result.failure(e)
            }
            if (dropped.remove(key)) {
                outcome.getOrNull()?.let { uploaded -> quietly("discard ${uploaded.id}") { api.discard(uploaded.id) } }
                return@launch
            }
            jobs.remove(key)
            if (mutableChips.value.none { it.key == key }) return@launch
            outcome.fold(
                onSuccess = { uploaded -> set(key) { it.copy(status = UploadStatus.Ready, failure = null, again = false, uploaded = uploaded) } },
                onFailure = { error ->
                    val failure = uploadFailure(error as Exception)
                    val status = if (failure == UploadFailure.Rejected) UploadStatus.Rejected else UploadStatus.Failed
                    set(key) { it.copy(status = status, failure = failure) }
                },
            )
        }
    }

    private fun limitFor(mime: String): Long = if (mime.startsWith(VIDEO_MIME_PREFIX)) MAX_VIDEO_BYTES else MAX_FILE_BYTES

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

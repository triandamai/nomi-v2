package ai.nomi.feature.files

import ai.nomi.data.SnapshotJson
import ai.nomi.driver.AttachmentScope
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.StagedAttachment
import ai.nomi.driver.StagedAttachmentState
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.encodeToJsonElement
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val PDF = "mutasi-bca-okt-2026.pdf"
private const val PDF_MIME = "application/pdf"
private const val PDF_SIZE = 4_404_019L
private const val PHOTO = "struk-kopi.jpg"
private const val MAX_FILE_BYTES_FIXTURE = 10L * 1024L * 1024L
private const val MAX_VIDEO_BYTES_FIXTURE = 50L * 1024L * 1024L
private val BYTES = byteArrayOf(1, 2, 3)

private fun reference(id: String, name: String) =
    """<attachment id="$id" name="$name" kind="pdf" mime="$PDF_MIME" size="$PDF_SIZE" />"""

private fun stagedReady(localId: String, scope: String, name: String, mime: String = PDF_MIME, size: Long = PDF_SIZE) = StagedAttachment(
    localId = localId,
    scope = scope,
    filename = name,
    mimeType = mime,
    byteLen = size,
    sizeLabel = "$size B",
    state = StagedAttachmentState.Ready,
    serverId = "id-$name",
)

private fun stagedFailed(
    localId: String,
    scope: String,
    name: String,
    error: CoreError,
    mime: String = PDF_MIME,
    size: Long = PDF_SIZE,
) = StagedAttachment(
    localId = localId,
    scope = scope,
    filename = name,
    mimeType = mime,
    byteLen = size,
    sizeLabel = "$size B",
    state = StagedAttachmentState.Failed,
    error = error,
)

private class AttachmentDriverFixture(
    val driver: FakeChatCoreDriver = FakeChatCoreDriver(),
    private val scopeKey: String = "home",
) {
    val gates = mutableMapOf<String, CompletableDeferred<Unit>>()
    val refusals = mutableMapOf<String, CoreError>()
    val thrownRefusals = mutableMapOf<String, CoreError>()
    val stagedRows = mutableListOf<StagedAttachment>()
    val uploads = mutableListOf<Pair<String, String>>()
    val uploadedByteLens = mutableListOf<Long>()
    val retried = mutableListOf<String>()
    val removed = mutableListOf<String>()
    val clearedScopes = mutableListOf<AttachmentScope>()

    init {
        driver.setSnapshotProvider { query, _ ->
            when (query) {
                is SnapshotQuery.Attachments -> SnapshotData.Attachments(stagedRows.filter { it.scope == query.scope })
                else -> SnapshotData.Attachments(emptyList())
            }
        }
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.StageAttachment -> {
                    uploads += cmd.filename to cmd.mimeType
                    uploadedByteLens += cmd.byteLen
                    gates[cmd.filename]?.await()
                    thrownRefusals[cmd.filename]?.let { throw CoreDriverException(it) }
                    val localId = "local-${cmd.filename}"
                    val refusal = refusals[cmd.filename]
                    val row = if (refusal != null) {
                        stagedFailed(localId, scopeKey, cmd.filename, refusal, cmd.mimeType, cmd.byteLen)
                    } else {
                        stagedReady(localId, scopeKey, cmd.filename, cmd.mimeType, cmd.byteLen)
                    }
                    stagedRows.removeAll { it.localId == localId }
                    stagedRows += row
                    CommandResultData.Payload(SnapshotJson.encodeToJsonElement(row))
                }
                is CoreCommand.RetryAttachmentUpload -> {
                    retried += cmd.localId
                    val existing = stagedRows.firstOrNull { it.localId == cmd.localId } ?: error("missing staged ${cmd.localId}")
                    gates[existing.filename]?.await()
                    thrownRefusals[existing.filename]?.let { throw CoreDriverException(it) }
                    val refusal = refusals[existing.filename]
                    val row = if (refusal != null) {
                        stagedFailed(existing.localId, existing.scope, existing.filename, refusal, existing.mimeType, existing.byteLen)
                    } else {
                        stagedReady(existing.localId, existing.scope, existing.filename, existing.mimeType, existing.byteLen)
                    }
                    stagedRows.removeAll { it.localId == existing.localId }
                    stagedRows += row
                    CommandResultData.Payload(SnapshotJson.encodeToJsonElement(row))
                }
                is CoreCommand.RemoveAttachment -> {
                    removed += cmd.localId
                    stagedRows.removeAll { it.localId == cmd.localId }
                    CommandResultData.Accepted
                }
                is CoreCommand.ClearAttachments -> {
                    clearedScopes += cmd.scope
                    stagedRows.clear()
                    CommandResultData.Accepted
                }
                else -> null
            }
        }
    }
}

private fun picked(name: String, mime: String = PDF_MIME, size: Long = PDF_SIZE) = PickedFile(name, mime, size) { BYTES }

@OptIn(ExperimentalCoroutinesApi::class)
class ComposerUploadsTest {
    private fun TestScope.uploads(
        fixture: AttachmentDriverFixture,
        scope: AttachmentScope = AttachmentScope.Home,
    ) = ComposerUploads(backgroundScope, fixture.driver, scope)

    @Test
    fun a_picked_file_uploads_at_once_and_its_tag_goes_after_the_text() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply { gates[PDF] = CompletableDeferred() }
        val uploads = uploads(fixture)

        uploads.add(listOf(picked(PDF)))

        val uploading = uploads.chips.value.single()
        assertEquals(UploadStatus.Uploading, uploading.status)
        assertEquals(listOf(PDF to PDF_MIME), fixture.uploads)
        assertEquals(Blocked.Uploading, blockedReason(uploads.chips.value))
        assertEquals("Uploading · 4,2 MB", chipDetail(uploading))
        assertTrue(uploads.readyAttachmentIds().isEmpty())

        fixture.gates.getValue(PDF).complete(Unit)

        val ready = uploads.chips.value.single()
        assertEquals(UploadStatus.Ready, ready.status)
        assertEquals("PDF · 4,2 MB", chipDetail(ready))
        assertNull(blockedReason(uploads.chips.value))
        assertEquals(listOf("local-$PDF"), uploads.readyAttachmentIds())
        assertEquals("id-$PDF", ready.uploaded?.id)
        assertEquals("Ini mutasi bulan Oktober\n\n${reference("id-$PDF", PDF)}", uploads.message("  Ini mutasi bulan Oktober "))
        assertEquals(reference("id-$PDF", PDF), uploads.message(""))
    }

    @Test
    fun a_failed_upload_says_why_blocks_send_and_can_be_removed() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply {
            thrownRefusals[PDF] = CoreError.StorageLimitError(quotaExceeded = false, userMessage = "file is too big")
        }
        val uploads = uploads(fixture)

        uploads.add(listOf(picked(PDF), picked(PHOTO, "image/jpeg")))

        val failed = uploads.chips.value.first()
        assertEquals(UploadStatus.Failed, failed.status)
        assertEquals(UploadFailure.TooLarge, failed.failure)
        assertEquals("Upload failed · too large", chipDetail(failed))
        assertEquals(Blocked.Failed(1), blockedReason(uploads.chips.value))
        assertEquals("1 file didn’t upload. Retry or remove it to send.", blockedLine(blockedReason(uploads.chips.value)))

        uploads.remove(failed.key)

        assertEquals(listOf(PHOTO), uploads.chips.value.map { it.name })
        assertNull(blockedReason(uploads.chips.value))
        assertEquals("$PDF removed · 1 file ready", uploads.removedLine.value)
        assertTrue(fixture.removed.isEmpty(), "a failed upload refused before staging is never on the backend")
    }

    @Test
    fun a_file_the_backend_cannot_read_is_rejected_and_must_go() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply {
            refusals["kasir.dmg"] = CoreError.ValidationError(code = "unsupported_attachment", userMessage = "unsupported_type")
        }
        val uploads = uploads(fixture)

        uploads.add(listOf(picked("kasir.dmg", "application/x-apple-diskimage")))

        val rejected = uploads.chips.value.single()
        assertEquals(UploadStatus.Rejected, rejected.status)
        assertEquals(".dmg files can’t be read", chipDetail(rejected))
        assertEquals("Remove kasir.dmg to send.", blockedLine(blockedReason(uploads.chips.value)))
    }

    @Test
    fun retry_uploads_again_using_retry_command_when_staged() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply {
            refusals[PDF] = CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline")
        }
        val uploads = uploads(fixture)
        uploads.add(listOf(picked(PDF)))
        assertEquals(UploadFailure.ConnectionLost, uploads.chips.value.single().failure)

        fixture.refusals.remove(PDF)
        fixture.gates[PDF] = CompletableDeferred()
        uploads.retry(uploads.chips.value.single().key)

        val again = uploads.chips.value.single()
        assertEquals(UploadStatus.Uploading, again.status)
        assertEquals("Uploading again · 4,2 MB", chipDetail(again))

        fixture.gates.getValue(PDF).complete(Unit)
        assertEquals(UploadStatus.Ready, uploads.chips.value.single().status)
        assertEquals(1, fixture.uploads.size)
        assertEquals(listOf("local-$PDF"), fixture.retried)
    }

    @Test
    fun retry_restages_when_initial_stage_threw_before_staging() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply {
            thrownRefusals[PDF] = CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline")
        }
        val uploads = uploads(fixture)
        uploads.add(listOf(picked(PDF)))
        assertEquals(UploadFailure.ConnectionLost, uploads.chips.value.single().failure)

        fixture.thrownRefusals.remove(PDF)
        fixture.gates[PDF] = CompletableDeferred()
        uploads.retry(uploads.chips.value.single().key)

        val again = uploads.chips.value.single()
        assertEquals(UploadStatus.Uploading, again.status)
        assertEquals("Uploading again · 4,2 MB", chipDetail(again))

        fixture.gates.getValue(PDF).complete(Unit)
        assertEquals(UploadStatus.Ready, uploads.chips.value.single().status)
        assertEquals(2, fixture.uploads.size)
        assertTrue(fixture.retried.isEmpty())
    }

    @Test
    fun a_file_removed_mid_upload_is_deleted_once_the_upload_lands() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply { gates[PDF] = CompletableDeferred() }
        val uploads = uploads(fixture)
        uploads.add(listOf(picked(PDF), picked(PHOTO, "image/jpeg")))

        uploads.remove(uploads.chips.value.first().key)
        assertEquals(listOf(PHOTO), uploads.chips.value.map { it.name })
        assertTrue(fixture.removed.isEmpty(), "nothing to delete until the backend has it")

        fixture.gates.getValue(PDF).complete(Unit)
        assertEquals(listOf("local-$PDF"), fixture.removed)
        assertEquals(listOf(PHOTO), uploads.chips.value.map { it.name })
        assertNull(uploads.removedLine.value, "only a file that didn't make it leaves a line")

        uploads.remove(uploads.chips.value.single().key)
        assertEquals(listOf("local-$PDF", "local-$PHOTO"), fixture.removed)
        assertTrue(uploads.chips.value.isEmpty())
    }

    @Test
    fun a_file_removed_mid_upload_that_then_fails_needs_no_delete() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply {
            gates[PDF] = CompletableDeferred()
            thrownRefusals[PDF] = CoreError.InternalError(userMessage = "server_error")
        }
        val uploads = uploads(fixture)
        uploads.add(listOf(picked(PDF)))

        uploads.remove(uploads.chips.value.single().key)
        fixture.gates.getValue(PDF).complete(Unit)

        assertTrue(fixture.removed.isEmpty())
        assertTrue(uploads.chips.value.isEmpty())
    }

    @Test
    fun file_size_limits_are_enforced_by_the_driver_not_the_client() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture().apply {
            thrownRefusals["rekaman-rapat.pdf"] = CoreError.StorageLimitError(maxBytes = MAX_FILE_BYTES_FIXTURE, quotaExceeded = false, userMessage = "too large")
            thrownRefusals["video-pembukaan.mov"] = CoreError.StorageLimitError(maxBytes = MAX_VIDEO_BYTES_FIXTURE, quotaExceeded = false, userMessage = "too large")
        }
        val uploads = uploads(fixture)
        val tooBig = picked("rekaman-rapat.pdf", PDF_MIME, MAX_FILE_BYTES_FIXTURE + 1)
        val bigVideo = picked("video-warung.mp4", "video/mp4", MAX_FILE_BYTES_FIXTURE + 1)
        val tooBigVideo = picked("video-pembukaan.mov", "video/quicktime", MAX_VIDEO_BYTES_FIXTURE + 1)

        uploads.add(listOf(tooBig, bigVideo, tooBigVideo))

        val (pdf, video, longVideo) = uploads.chips.value
        assertEquals(UploadStatus.Failed, pdf.status)
        assertEquals(UploadFailure.TooLarge, pdf.failure)
        assertEquals("Upload failed · too large", chipDetail(pdf))
        assertEquals(UploadStatus.Ready, video.status)
        assertEquals(UploadFailure.TooLarge, longVideo.failure)
        assertEquals(
            listOf(MAX_FILE_BYTES_FIXTURE + 1, MAX_FILE_BYTES_FIXTURE + 1, MAX_VIDEO_BYTES_FIXTURE + 1),
            fixture.uploadedByteLens,
        )
    }

    @Test
    fun files_going_with_a_message_stay_put_until_it_is_sent() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture()
        val uploads = uploads(fixture)
        uploads.add(listOf(picked(PDF)))
        val keys = uploads.hold()
        assertEquals(setOf(uploads.chips.value.single().key), keys)

        uploads.remove(keys.single())
        assertEquals(1, uploads.chips.value.size, "a file in a message being sent can't be taken out")
        assertTrue(fixture.removed.isEmpty())

        uploads.release(keys)
        uploads.remove(keys.single())
        assertTrue(uploads.chips.value.isEmpty(), "a send that failed gives the files back")
        assertEquals(listOf("local-$PDF"), fixture.removed)
    }

    @Test
    fun sent_files_belong_to_the_message_and_are_not_deleted() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture()
        val uploads = uploads(fixture)
        uploads.add(listOf(picked(PDF)))

        uploads.sent(uploads.hold())

        assertTrue(uploads.chips.value.isEmpty())
        assertTrue(fixture.removed.isEmpty())
        assertEquals(listOf<AttachmentScope>(AttachmentScope.Home), fixture.clearedScopes)
    }

    @Test
    fun snapshot_updates_reconcile_matching_scope_and_ignore_other_scopes() = runTest(UnconfinedTestDispatcher()) {
        val fixture = AttachmentDriverFixture(scopeKey = "chat:abc")
        val uploads = uploads(fixture, scope = AttachmentScope.Chat("AbC"))

        fixture.stagedRows += stagedReady("srv-1", "chat:abc", PDF)
        fixture.driver.emitEvent(
            DomainEventType.AttachmentStateChanged,
            DomainEvent.AttachmentStateChanged(scope = "home", localId = "other", state = "ready"),
        )
        assertTrue(uploads.chips.value.isEmpty())

        fixture.driver.emitEvent(
            DomainEventType.AttachmentStateChanged,
            DomainEvent.AttachmentStateChanged(scope = "chat:abc", localId = "srv-1", state = "ready", serverId = "id-$PDF"),
        )
        val chip = uploads.chips.value.single()
        assertEquals("srv-1", chip.key)
        assertEquals(UploadStatus.Ready, chip.status)
        assertEquals(listOf("srv-1"), uploads.readyAttachmentIds())
    }

    @Test
    fun failures_read_from_core_error_as_expected() {
        assertEquals(UploadFailure.StorageFull, uploadFailure(CoreError.StorageLimitError(quotaExceeded = true, userMessage = "full")))
        assertEquals(UploadFailure.TooLarge, uploadFailure(CoreError.StorageLimitError(quotaExceeded = false, userMessage = "too large")))
        assertEquals(UploadFailure.Rejected, uploadFailure(CoreError.ValidationError(code = "unsupported_attachment", userMessage = "bad")))
        assertEquals(UploadFailure.ConnectionLost, uploadFailure(CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline")))
        assertEquals(UploadFailure.ServerError, uploadFailure(CoreError.InternalError(userMessage = "boom")))
        assertEquals(UploadFailure.ServerError, uploadFailure(CoreError.RateLimitError(userMessage = "slow down")))
        assertEquals(UploadFailure.ConnectionLost, uploadFailure(IllegalStateException("offline")))
        assertEquals(UploadFailure.TooLarge, uploadFailure(CoreDriverException(CoreError.StorageLimitError(quotaExceeded = false, userMessage = "big"))))
        assertEquals("2 files didn’t upload. Retry or remove them to send.", blockedLine(Blocked.Failed(2)))
        assertNull(blockedLine(Blocked.Uploading))
    }
}

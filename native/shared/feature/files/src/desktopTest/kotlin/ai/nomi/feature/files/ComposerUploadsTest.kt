package ai.nomi.feature.files

import ai.nomi.designsystem.i18n.text
import ai.nomi.network.ApiException
import ai.nomi.network.AttachmentsApi
import ai.nomi.network.UploadedAttachmentDto
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import ai.nomi.designsystem.i18n.UiText
import kotlinx.coroutines.runBlocking
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val PDF = "mutasi-bca-okt-2026.pdf"
private const val PDF_MIME = "application/pdf"
private const val PDF_SIZE = 4_404_019L
private const val PHOTO = "struk-kopi.jpg"
private const val HTTP_TOO_LARGE = 413
private const val HTTP_UNSUPPORTED = 415
private const val HTTP_SERVER_ERROR = 500
private val BYTES = byteArrayOf(1, 2, 3)

private fun reference(id: String, name: String) =
    """<attachment id="$id" name="$name" kind="pdf" mime="$PDF_MIME" size="$PDF_SIZE"/>"""

/** The backend: each upload waits on its own gate, then answers with the file or a refusal. */
private class FakeAttachments : AttachmentsApi {
    val gates = mutableMapOf<String, CompletableDeferred<Unit>>()
    val refusals = mutableMapOf<String, Exception>()
    val uploads = mutableListOf<Pair<String, String>>()
    val discarded = mutableListOf<String>()

    override suspend fun upload(name: String, mime: String, bytes: ByteArray, kind: String?): UploadedAttachmentDto {
        uploads += name to mime
        gates[name]?.await()
        refusals[name]?.let { throw it }
        val id = "id-$name"
        return UploadedAttachmentDto(id, name, "pdf", mime, PDF_SIZE, reference(id, name))
    }

    override suspend fun discard(id: String) {
        discarded += id
    }

    override suspend fun preview(id: String): ByteArray = ByteArray(0)

    override suspend fun content(id: String): ByteArray = ByteArray(0)
}

private fun picked(name: String, mime: String = PDF_MIME) = PickedFile(name, mime, PDF_SIZE) { BYTES }

@OptIn(ExperimentalCoroutinesApi::class)
class ComposerUploadsTest {
    private fun TestScope.uploads(api: FakeAttachments) = ComposerUploads(backgroundScope, api)

    @Test
    fun a_picked_file_uploads_at_once_and_its_tag_goes_after_the_text() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments().apply { gates[PDF] = CompletableDeferred() }
        val uploads = uploads(api)

        uploads.add(listOf(picked(PDF)))

        val uploading = uploads.chips.value.single()
        assertEquals(UploadStatus.Uploading, uploading.status)
        assertEquals(listOf(PDF to PDF_MIME), api.uploads)
        assertEquals(Blocked.Uploading, blockedReason(uploads.chips.value))
        assertEquals("Uploading · 4,2 MB", chipDetail(uploading).now())

        api.gates.getValue(PDF).complete(Unit)

        val ready = uploads.chips.value.single()
        assertEquals(UploadStatus.Ready, ready.status)
        assertEquals("PDF · 4,2 MB", chipDetail(ready).now())
        assertNull(blockedReason(uploads.chips.value))
        assertEquals("Ini mutasi bulan Oktober\n\n${reference("id-$PDF", PDF)}", uploads.message("  Ini mutasi bulan Oktober "))
        assertEquals(reference("id-$PDF", PDF), uploads.message(""))
    }

    @Test
    fun a_failed_upload_says_why_blocks_send_and_can_be_removed() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments().apply { refusals[PDF] = ApiException(HTTP_TOO_LARGE, "file is too big") }
        val uploads = uploads(api)

        uploads.add(listOf(picked(PDF), picked(PHOTO, "image/jpeg")))

        val failed = uploads.chips.value.first()
        assertEquals(UploadStatus.Failed, failed.status)
        assertEquals(UploadFailure.TooLarge, failed.failure)
        assertEquals("Upload failed · too large", chipDetail(failed).now())
        assertEquals(Blocked.Failed(1), blockedReason(uploads.chips.value))
        assertEquals("1 file didn’t upload. Retry or remove it to send.", blockedLine(blockedReason(uploads.chips.value))?.now())

        uploads.remove(failed.key)

        assertEquals(listOf(PHOTO), uploads.chips.value.map { it.name })
        assertNull(blockedReason(uploads.chips.value))
        assertEquals("$PDF removed · 1 file ready", uploads.removedLine.value?.now())
        assertTrue(api.discarded.isEmpty(), "a failed upload is never on the backend")
    }

    @Test
    fun a_file_the_backend_cannot_read_is_rejected_and_must_go() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments().apply { refusals["kasir.dmg"] = ApiException(HTTP_UNSUPPORTED, "unsupported_type") }
        val uploads = uploads(api)

        uploads.add(listOf(picked("kasir.dmg", "application/x-apple-diskimage")))

        val rejected = uploads.chips.value.single()
        assertEquals(UploadStatus.Rejected, rejected.status)
        assertEquals(".dmg files can’t be read", chipDetail(rejected).now())
        assertEquals("Remove kasir.dmg to send.", blockedLine(blockedReason(uploads.chips.value))?.now())
    }

    @Test
    fun retry_uploads_again_from_the_start() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments().apply { refusals[PDF] = IllegalStateException("offline") }
        val uploads = uploads(api)
        uploads.add(listOf(picked(PDF)))
        assertEquals(UploadFailure.ConnectionLost, uploads.chips.value.single().failure)

        api.refusals.remove(PDF)
        api.gates[PDF] = CompletableDeferred()
        uploads.retry(uploads.chips.value.single().key)

        val again = uploads.chips.value.single()
        assertEquals(UploadStatus.Uploading, again.status)
        assertEquals("Uploading again · 4,2 MB", chipDetail(again).now())

        api.gates.getValue(PDF).complete(Unit)
        assertEquals(UploadStatus.Ready, uploads.chips.value.single().status)
        assertEquals(2, api.uploads.size)
    }

    @Test
    fun a_file_removed_mid_upload_is_deleted_once_the_upload_lands() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments().apply { gates[PDF] = CompletableDeferred() }
        val uploads = uploads(api)
        uploads.add(listOf(picked(PDF), picked(PHOTO, "image/jpeg")))

        uploads.remove(uploads.chips.value.first().key)
        assertEquals(listOf(PHOTO), uploads.chips.value.map { it.name })
        assertTrue(api.discarded.isEmpty(), "nothing to delete until the backend has it")

        // The engine's request runs on after Remove: once it lands, the file it made is deleted.
        api.gates.getValue(PDF).complete(Unit)
        assertEquals(listOf("id-$PDF"), api.discarded)
        assertEquals(listOf(PHOTO), uploads.chips.value.map { it.name })
        assertNull(uploads.removedLine.value, "only a file that didn't make it leaves a line")

        uploads.remove(uploads.chips.value.single().key)
        assertEquals(listOf("id-$PDF", "id-$PHOTO"), api.discarded)
        assertTrue(uploads.chips.value.isEmpty())
    }

    @Test
    fun a_file_removed_mid_upload_that_then_fails_needs_no_delete() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments().apply {
            gates[PDF] = CompletableDeferred()
            refusals[PDF] = ApiException(HTTP_SERVER_ERROR, "server_error")
        }
        val uploads = uploads(api)
        uploads.add(listOf(picked(PDF)))

        uploads.remove(uploads.chips.value.single().key)
        api.gates.getValue(PDF).complete(Unit)

        assertTrue(api.discarded.isEmpty())
        assertTrue(uploads.chips.value.isEmpty())
    }

    @Test
    fun a_file_over_the_limit_fails_as_too_large_without_being_read() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments()
        val uploads = uploads(api)
        var reads = 0
        val tooBig = PickedFile("rekaman-rapat.pdf", PDF_MIME, MAX_FILE_BYTES + 1) { reads++; BYTES }
        val bigVideo = PickedFile("video-warung.mp4", "video/mp4", MAX_FILE_BYTES + 1) { reads++; BYTES }
        val tooBigVideo = PickedFile("video-pembukaan.mov", "video/quicktime", MAX_VIDEO_BYTES + 1) { reads++; BYTES }

        uploads.add(listOf(tooBig, bigVideo, tooBigVideo))

        val (pdf, video, longVideo) = uploads.chips.value
        assertEquals(UploadStatus.Failed, pdf.status)
        assertEquals(UploadFailure.TooLarge, pdf.failure)
        assertEquals("Upload failed · too large", chipDetail(pdf).now())
        assertEquals(UploadStatus.Ready, video.status, "a video may be bigger than other files")
        assertEquals(UploadFailure.TooLarge, longVideo.failure)
        assertEquals(1, reads, "only the file under its limit was read")
        assertEquals(listOf("video-warung.mp4" to "video/mp4"), api.uploads)
    }

    @Test
    fun files_going_with_a_message_stay_put_until_it_is_sent() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments()
        val uploads = uploads(api)
        uploads.add(listOf(picked(PDF)))
        val keys = uploads.hold()
        assertEquals(setOf(uploads.chips.value.single().key), keys)

        uploads.remove(keys.single())
        assertEquals(1, uploads.chips.value.size, "a file in a message being sent can't be taken out")
        assertTrue(api.discarded.isEmpty())

        uploads.release(keys)
        uploads.remove(keys.single())
        assertTrue(uploads.chips.value.isEmpty(), "a send that failed gives the files back")
        assertEquals(listOf("id-$PDF"), api.discarded)
    }

    @Test
    fun sent_files_belong_to_the_message_and_are_not_deleted() = runTest(UnconfinedTestDispatcher()) {
        val api = FakeAttachments()
        val uploads = uploads(api)
        uploads.add(listOf(picked(PDF)))

        uploads.sent(uploads.hold())

        assertTrue(uploads.chips.value.isEmpty())
        assertTrue(api.discarded.isEmpty())
    }

    @Test
    fun failures_read_from_the_status_as_the_web_does() = runTest {
        assertEquals(UploadFailure.StorageFull, uploadFailure(ApiException(507, "storage_full")))
        assertEquals(UploadFailure.TooLarge, uploadFailure(ApiException(HTTP_TOO_LARGE, "too_large")))
        assertEquals(UploadFailure.Rejected, uploadFailure(ApiException(HTTP_UNSUPPORTED, "unsupported_type")))
        assertEquals(UploadFailure.ServerError, uploadFailure(ApiException(HTTP_SERVER_ERROR, "server_error")))
        assertEquals(UploadFailure.ConnectionLost, uploadFailure(IllegalStateException("offline")))
        assertEquals("2 files didn’t upload. Retry or remove them to send.", blockedLine(Blocked.Failed(2))?.now())
        assertNull(blockedLine(Blocked.Uploading))
    }
}

/** Resolves on the test thread, so a suspended resource read never moves the Unconfined test body onto another thread mid-upload. */
private fun UiText.now(): String = runBlocking { text() }

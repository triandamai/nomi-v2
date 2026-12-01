package ai.nomi.app

import ai.nomi.data.ChatRepository
import ai.nomi.data.ForegroundChat
import ai.nomi.data.SessionRepository
import ai.nomi.data.SessionScope
import ai.nomi.feature.chat.ChatViewModel
import ai.nomi.feature.home.HomeViewModel
import ai.nomi.network.HomeApi
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.UploadStatus
import ai.nomi.network.AttachmentsApi
import ai.nomi.network.UploadedAttachmentDto
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import org.koin.mp.KoinPlatform
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The chat composer's files: a message waits for its uploads, then carries each file's tag after the text. */
class ChatAttachmentsTest {
    private val graph = TestGraph()
    private val gate = CompletableDeferred<Unit>()
    private val api = object : AttachmentsApi {
        override suspend fun upload(name: String, mime: String, bytes: ByteArray, kind: String?): UploadedAttachmentDto {
            gate.await()
            return UploadedAttachmentDto(FILE_ID, name, "pdf", mime, SIZE, TAG)
        }

        override suspend fun discard(id: String) = Unit

        override suspend fun preview(id: String) = ByteArray(0)

        override suspend fun content(id: String) = ByteArray(0)
    }
    private lateinit var viewModel: ChatViewModel
    private lateinit var chats: ChatRepository

    @BeforeTest
    fun start() {
        startKoin { modules(graph.modules) }
        val koin = KoinPlatform.getKoin()
        koin.get<SessionScope>().open()
        chats = koin.get()
        viewModel = runBlocking(Dispatchers.Main) {
            ChatViewModel(CHAT_ID, chats, koin.get<SessionRepository>(), koin.get<ForegroundChat>(), attachments = api)
        }
    }

    @AfterTest
    fun stop() = stopKoin()

    private fun onMain(block: () -> Unit) = runBlocking { withContext(Dispatchers.Main) { block() } }

    @Test
    fun send_waits_for_the_upload_then_the_message_carries_the_tag() = runBlocking {
        assertTrue(viewModel.canAttach)
        graph.backend.recordSends = true
        onMain {
            viewModel.attach(listOf(PickedFile(NAME, MIME, SIZE) { byteArrayOf(1) }))
            viewModel.onDraftChange(TEXT)
        }
        val uploading = withTimeout(TIMEOUT_MS) { viewModel.composer.first { it.files.isNotEmpty() } }
        assertEquals(UploadStatus.Uploading, uploading.files.single().status)

        onMain { viewModel.send() }
        assertEquals(TEXT, viewModel.composer.value.draft, "nothing goes while a file is uploading")
        assertEquals(false, viewModel.composer.value.sending)
        assertTrue(graph.backend.sent.isEmpty())

        gate.complete(Unit)
        withTimeout(TIMEOUT_MS) { viewModel.composer.first { it.files.singleOrNull()?.status == UploadStatus.Ready } }
        onMain { viewModel.send() }

        val sent = withTimeout(TIMEOUT_MS) { viewModel.composer.first { it.draft.isEmpty() && !it.sending } }
        assertTrue(sent.files.isEmpty(), "the file went with the message")
        assertEquals(listOf(CHAT_ID to "$TEXT\n\n$TAG"), graph.backend.sent)
    }

    @Test
    fun home_starts_a_chat_whose_first_message_carries_the_tag() = runBlocking {
        graph.backend.recordSends = true
        val koin = KoinPlatform.getKoin()
        val home = runBlocking(Dispatchers.Main) {
            HomeViewModel(koin.get<SessionRepository>(), chats, koin.get<HomeApi>(), attachments = api)
        }
        assertTrue(home.canAttach)
        gate.complete(Unit)
        onMain {
            home.attach(listOf(PickedFile(NAME, MIME, SIZE) { byteArrayOf(1) }))
            home.onDraftChange(TEXT)
        }
        withTimeout(TIMEOUT_MS) { home.files.first { it.singleOrNull()?.status == UploadStatus.Ready } }
        var opened: String? = null
        onMain { home.startChat { opened = it } }

        // The files leave the card once the first message is queued.
        withTimeout(TIMEOUT_MS) { home.files.first { it.isEmpty() } }
        assertEquals(listOf(RECORDED_CHAT to "$TEXT\n\n$TAG"), graph.backend.sent)
        withTimeout(TIMEOUT_MS) { while (opened == null) delay(POLL_MS) }
        assertEquals(RECORDED_CHAT, opened)
    }

    private companion object {
        const val CHAT_ID = "s1"
        const val FILE_ID = "a1b2c3d4-file"
        const val NAME = "mutasi-bca-okt-2026.pdf"
        const val MIME = "application/pdf"
        const val SIZE = 4_404_019L
        const val TEXT = "Ini mutasi bulan Oktober, Budi Santoso"
        const val TAG = """<attachment id="$FILE_ID" name="$NAME" kind="pdf" mime="$MIME" size="$SIZE"/>"""
        const val TIMEOUT_MS = 5_000L
        const val POLL_MS = 10L
    }
}

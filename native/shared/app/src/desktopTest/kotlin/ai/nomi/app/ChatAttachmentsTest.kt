package ai.nomi.app

import ai.nomi.feature.chat.ChatViewModel
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.UploadStatus
import ai.nomi.feature.home.HomeViewModel
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class ChatAttachmentsTest {
    private val graph = TestGraph()
    private val gate = CompletableDeferred<Unit>()
    private lateinit var viewModel: ChatViewModel

    @BeforeTest
    fun start() {
        graph.attachmentGate = gate
        graph.uploadedServerId = FILE_ID
        graph.uploadedFilename = NAME
        graph.uploadedMime = MIME
        graph.uploadedSize = SIZE
        startKoin { modules(graph.modules) }
        viewModel = runBlocking(Dispatchers.Main) {
            ChatViewModel(CHAT_ID, graph.driver)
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
        assertEquals(1, graph.backend.sent.size)
        assertEquals(CHAT_ID, graph.backend.sent.single().first)
        assertTrue(graph.backend.sent.single().second.startsWith(TEXT))
        assertTrue(graph.backend.sent.single().second.contains(FILE_ID))
    }

    @Test
    fun home_starts_a_chat_whose_first_message_carries_the_staged_attachment() = runBlocking {
        graph.backend.recordSends = true
        val home = runBlocking(Dispatchers.Main) {
            HomeViewModel(graph.driver)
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

        withTimeout(TIMEOUT_MS) { home.files.first { it.isEmpty() } }
        assertEquals(listOf(RECORDED_CHAT to TEXT), graph.backend.sent)
        assertEquals(listOf(listOf("local-1")), graph.backend.sentAttachments)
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
        const val TIMEOUT_MS = 5_000L
        const val POLL_MS = 10L
    }
}

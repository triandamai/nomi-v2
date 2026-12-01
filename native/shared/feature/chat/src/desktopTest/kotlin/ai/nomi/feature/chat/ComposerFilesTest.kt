package ai.nomi.feature.chat

import ai.nomi.data.ChatState
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.UploadFailure
import ai.nomi.feature.files.UploadStatus
import ai.nomi.network.UploadedAttachmentDto
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import kotlinx.datetime.TimeZone
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

private val PhoneWidth = 390.dp
private val PhoneHeight = 844.dp
private val DeskWidth = 1024.dp
private val DeskHeight = 820.dp
private const val SIZE = 4_404_019L

private val READY = ComposerUpload(
    "file-1", "mutasi-bca-sep-2026.pdf", SIZE, UploadStatus.Ready,
    uploaded = UploadedAttachmentDto("f1", "mutasi-bca-sep-2026.pdf", "pdf", "application/pdf", SIZE, "<attachment id=\"f1\"/>"),
)
private val UPLOADING = ComposerUpload("file-2", "struk-kopi-26-jul.jpg", SIZE, UploadStatus.Uploading)
private val FAILED = ComposerUpload("file-3", "mutasi-bca-okt-2026.pdf", SIZE, UploadStatus.Failed, UploadFailure.ConnectionLost)

/** The chat's composer with files picked: the chips, why Send waits, and what Attach, Retry and Remove do. */
class ComposerFilesTest {
    @get:Rule val rule = createComposeRule()

    private val disabled = SemanticsMatcher.keyIsDefined(SemanticsProperties.Disabled)

    private fun show(
        files: List<ComposerUpload>,
        phone: Boolean,
        draft: String = "Ini mutasinya",
        onAttach: (() -> Unit)? = {},
        onRetry: (String) -> Unit = {},
        onRemove: (String) -> Unit = {},
        onSend: () -> Unit = {},
    ) {
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = phone) {
                CompositionLocalProvider(LocalWindowWidth provides if (phone) PhoneWidth else DeskWidth) {
                    Box(Modifier.size(if (phone) PhoneWidth else DeskWidth, if (phone) PhoneHeight else DeskHeight)) {
                        ChatContent(
                            "Mutasi BCA", ChatState(emptyList(), null, null), ChatComposerState(draft = draft, files = files), {}, onSend, {},
                            onBack = {}, timeZone = TimeZone.UTC, onAttach = onAttach, onRetryFile = onRetry, onRemoveFile = onRemove,
                        )
                    }
                }
            }
        }
    }

    @Test
    fun the_phone_composer_attaches_and_waits_for_an_upload() {
        var attached = 0
        var sent = 0
        show(listOf(READY, UPLOADING), phone = true, onAttach = { attached++ }, onSend = { sent++ })

        rule.onNodeWithContentDescription("Attach a file").performClick()
        assertEquals(1, attached)
        rule.onNodeWithText("PDF · 4,2 MB", useUnmergedTree = true).assertExists()
        rule.onNodeWithText("Uploading · 4,2 MB", useUnmergedTree = true).assertExists()
        rule.onNodeWithContentDescription("Send").assert(disabled)
    }

    @Test
    fun a_failed_file_says_why_send_is_off_and_can_be_retried_or_removed() {
        val retried = mutableListOf<String>()
        val removed = mutableListOf<String>()
        show(listOf(READY, FAILED), phone = false, onRetry = { retried += it }, onRemove = { removed += it })

        rule.onNodeWithText("Upload failed · connection lost", useUnmergedTree = true).assertExists()
        rule.onNodeWithText("1 file didn’t upload. Retry or remove it to send.", useUnmergedTree = true).assertExists()
        rule.onNodeWithContentDescription("Retry mutasi-bca-okt-2026.pdf").performClick()
        rule.onNodeWithContentDescription("Remove mutasi-bca-okt-2026.pdf").performClick()
        assertEquals(listOf("file-3"), retried)
        assertEquals(listOf("file-3"), removed)
    }

    @Test
    fun ready_files_alone_can_be_sent() {
        var sent = 0
        show(listOf(READY), phone = true, draft = "", onSend = { sent++ })

        rule.onNodeWithContentDescription("Send").performClick()
        assertEquals(1, sent)
    }

    @Test
    fun with_nowhere_to_upload_there_is_no_attach() {
        show(emptyList(), phone = true, onAttach = null)
        rule.onNodeWithContentDescription("Attach a file").assertDoesNotExist()
    }
}

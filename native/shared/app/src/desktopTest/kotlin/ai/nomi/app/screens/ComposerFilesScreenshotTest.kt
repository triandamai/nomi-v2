package ai.nomi.app.screens

import ai.nomi.data.ChatState
import ai.nomi.data.MESSAGE_STATUS_SENT
import ai.nomi.data.Message
import ai.nomi.feature.chat.ChatComposerState
import ai.nomi.feature.chat.ChatContent
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.UploadFailure
import ai.nomi.feature.files.UploadStatus
import ai.nomi.network.UploadedAttachmentDto
import androidx.compose.ui.test.junit4.createComposeRule
import kotlinx.datetime.TimeZone
import org.junit.Rule
import kotlin.test.Test

private const val SEP_SIZE = 4_404_019L
private const val PHOTO_SIZE = 1_887_437L
private const val OCT_SIZE = 5_242_880L

/** The chat's composer with files picked: one ready, one uploading, one that failed (`composerFiles` in ChatView.svelte). */
class ComposerFilesScreenshotTest {
    @get:Rule val rule = createComposeRule()

    private val chat = ChatState(
        messages = listOf(
            Message("u1", "s1", "user", null, null, "Tolong rekap pengeluaran warung bulan ini", null, 1, MESSAGE_STATUS_SENT),
            Message(
                "r1", "s1", "assistant", "money", "Finley",
                "Boleh. Kirim mutasi BCA September dan Oktober, nanti aku rekap per kategori. Total bulan lalu Rp 249.000 untuk bahan kopi.",
                null, 2, MESSAGE_STATUS_SENT,
            ),
        ),
        draft = null,
        activeAgent = null,
    )

    private val files = listOf(
        ComposerUpload(
            "file-1", "mutasi-bca-sep-2026.pdf", SEP_SIZE, UploadStatus.Ready,
            uploaded = UploadedAttachmentDto("f1", "mutasi-bca-sep-2026.pdf", "pdf", "application/pdf", SEP_SIZE, "<attachment id=\"f1\"/>"),
        ),
        ComposerUpload("file-2", "struk-kopi-26-jul.jpg", PHOTO_SIZE, UploadStatus.Uploading),
        ComposerUpload("file-3", "mutasi-bca-okt-2026.pdf", OCT_SIZE, UploadStatus.Failed, UploadFailure.ConnectionLost),
    )

    private fun capture(device: Device, dark: Boolean) = rule.captureScreen("chat_composer_files", device, dark) {
        ChatContent(
            "Rekap warung", chat, ChatComposerState(draft = "Ini mutasinya", files = files), {}, {}, {},
            onBack = {}, timeZone = TimeZone.UTC, onAttach = {},
        )
    }

    @Test fun phoneLight() = capture(Device.Phone, false)
    @Test fun phoneDark() = capture(Device.Phone, true)
    @Test fun wideLight() = capture(Device.Wide, false)
    @Test fun wideDark() = capture(Device.Wide, true)
}

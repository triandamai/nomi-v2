package ai.nomi.feature.files

import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.thread.ComposerFile
import ai.nomi.designsystem.ds.thread.FileNote
import ai.nomi.designsystem.ds.thread.FileStatus
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

// `composerFiles` in frontend-new's ChatView.svelte: the chips in a row that scrolls sideways, then the line that says a file
// that didn't make it was taken out. A phone's chips sit 6 apart and its line is padded [0,4] with a check; a desktop's 8.

private val PhoneChipGap = 6.dp
private val DeskChipGap = 8.dp
private val PhoneStackGap = 8.dp
private val DeskStackGap = 6.dp
private val RowPadTop = 6.dp
private val RowPadEnd = 6.dp
private val PhoneNotePadX = 4.dp
private val BlockedGap = 6.dp
private val BlockedGlyph = 12.dp

/** A chip's widest: the row scrolls sideways, so each chip needs its own bound for its name to lay out (`max-w-full`). */
private val ChipMaxWidth = 300.dp

private fun UploadStatus.shown(): FileStatus = when (this) {
    UploadStatus.Uploading -> FileStatus.Uploading
    UploadStatus.Ready -> FileStatus.Ready
    UploadStatus.Failed -> FileStatus.Failed
    UploadStatus.Rejected -> FileStatus.Rejected
}

/**
 * The composer's [files] and the [note] after one was taken out; Retry and Remove name a file by its key. [blocked] is why Send
 * is off, for a composer with no line of its own for it (Home's ask card), drawn as the phone composer draws it.
 */
@Composable
fun ComposerFiles(
    files: List<ComposerUpload>,
    note: String?,
    phone: Boolean,
    onRetry: (String) -> Unit,
    onRemove: (String) -> Unit,
    blocked: String? = null,
) {
    Column(verticalArrangement = Arrangement.spacedBy(if (phone) PhoneStackGap else DeskStackGap)) {
        if (files.isNotEmpty()) {
            Row(
                Modifier.horizontalScroll(rememberScrollState()).padding(top = RowPadTop, end = RowPadEnd),
                horizontalArrangement = Arrangement.spacedBy(if (phone) PhoneChipGap else DeskChipGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                files.forEach { file ->
                    ComposerFile(
                        name = file.name,
                        status = file.status.shown(),
                        detail = chipDetail(file).resolve(),
                        phone = phone,
                        onRetry = { onRetry(file.key) },
                        onRemove = { onRemove(file.key) },
                        modifier = Modifier.widthIn(max = ChipMaxWidth),
                    )
                }
            }
        }
        if (note != null) {
            FileNote(note, if (phone) Modifier.padding(horizontal = PhoneNotePadX) else Modifier, icon = if (phone) Lucide.Check else null, mono = true)
        }
        if (blocked != null) {
            Row(Modifier.padding(horizontal = PhoneNotePadX), horizontalArrangement = Arrangement.spacedBy(BlockedGap), verticalAlignment = Alignment.CenterVertically) {
                DsIcon(Lucide.Alert, BlockedGlyph, Ds.danger)
                DsText(blocked, Ds.caption, Ds.text2)
            }
        }
    }
}

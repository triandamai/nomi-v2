package ai.nomi.feature.files

import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

private val PhoneChipGap = 6.dp
private val DeskChipGap = 8.dp
private val PhoneStackGap = 8.dp
private val DeskStackGap = 6.dp
private val RowPadTop = 6.dp
private val RowPadEnd = 6.dp
private val PhoneNotePadX = 4.dp
private val BlockedGap = 6.dp
private val BlockedGlyph = 12.dp
private val ChipMaxWidth = 300.dp
private val ChipPadStart = 10.dp
private val ChipPadEnd = 8.dp
private val ChipPadY = 7.dp
private val ChipGap = 8.dp
private val ChipIcon = 14.dp
private val RemoveIcon = 13.dp
private val CoarseTouch = 44.dp
private val FineActionHeight = 26.dp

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
                    V4ComposerFileChip(
                        file = file,
                        phone = phone,
                        onRetry = { onRetry(file.key) },
                        onRemove = { onRemove(file.key) },
                        modifier = Modifier.widthIn(max = ChipMaxWidth),
                    )
                }
            }
        }
        if (note != null) {
            Row(
                modifier = if (phone) Modifier.padding(horizontal = PhoneNotePadX) else Modifier,
                horizontalArrangement = Arrangement.spacedBy(BlockedGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (phone) DsIcon(Lucide.Check, BlockedGlyph, Nv.text3)
                BasicText(
                    text = note,
                    style = NvType.monoSm.tabular().copy(color = Nv.text3),
                )
            }
        }
        if (blocked != null) {
            Row(
                Modifier.padding(horizontal = PhoneNotePadX),
                horizontalArrangement = Arrangement.spacedBy(BlockedGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Alert, BlockedGlyph, Nv.danger)
                BasicText(
                    text = blocked,
                    style = NvType.meta.copy(color = Nv.text2),
                )
            }
        }
    }
}

@Composable
private fun V4ComposerFileChip(
    file: ComposerUpload,
    phone: Boolean,
    onRetry: () -> Unit,
    onRemove: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val failed = file.status == UploadStatus.Failed || file.status == UploadStatus.Rejected
    val uploading = file.status == UploadStatus.Uploading
    val fill = if (failed) Nv.dangerSoft else Nv.surface
    val edge = if (failed) Nv.danger.copy(alpha = 0.36f) else Nv.border
    val touchMin = if (phone || NomiTheme.coarsePointer) CoarseTouch else FineActionHeight

    Row(
        modifier
            .clip(NvShapes.sm)
            .background(fill, NvShapes.sm)
            .border(1.dp, edge, NvShapes.sm)
            .padding(start = ChipPadStart, end = ChipPadEnd, top = ChipPadY, bottom = ChipPadY),
        horizontalArrangement = Arrangement.spacedBy(ChipGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        when {
            failed -> DsIcon(
                glyph = if (file.status == UploadStatus.Rejected) Lucide.FileX else Lucide.Alert,
                size = ChipIcon,
                tint = Nv.danger,
            )
            uploading -> DsSpinner(ChipIcon, Nv.text2)
            else -> DsIcon(Lucide.FileText, ChipIcon, Nv.text2)
        }
        Column(
            modifier = Modifier.weight(1f, fill = false),
            verticalArrangement = Arrangement.spacedBy(1.dp),
        ) {
            BasicText(
                text = file.name,
                style = NvType.monoSm.copy(color = Nv.text),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            BasicText(
                text = chipDetail(file),
                style = NvType.meta.tabular().copy(color = if (failed) Nv.danger else Nv.text3),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (file.status == UploadStatus.Failed) {
            Box(
                Modifier
                    .heightIn(min = touchMin)
                    .clip(NvShapes.xs)
                    .clickable(role = Role.Button, onClick = onRetry)
                    .semantics { contentDescription = "Retry ${file.name}" }
                    .padding(horizontal = 6.dp),
                contentAlignment = Alignment.Center,
            ) {
                BasicText(
                    text = "Retry",
                    style = NvType.meta.copy(color = Nv.text, fontWeight = FontWeight.Medium),
                    maxLines = 1,
                )
            }
        }
        Box(
            Modifier
                .size(touchMin)
                .clip(NvShapes.xs)
                .clickable(role = Role.Button, onClick = onRemove)
                .semantics { contentDescription = "Remove ${file.name}" },
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.X, RemoveIcon, if (failed) Nv.danger else Nv.text3)
        }
    }
}

package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.ds.thread.SentFileItem
import ai.nomi.designsystem.ds.thread.SentFiles
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import org.jetbrains.compose.resources.decodeToImageBitmap
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.attachment_close
import ai.nomi.feature.chat.resources.attachment_close_image
import ai.nomi.feature.chat.resources.attachment_open
import ai.nomi.feature.chat.resources.file_kind_file
import org.jetbrains.compose.resources.stringResource

private val ImagesMaxWidth = 280.dp
private val ImageGap = 4.dp
private const val GRID_COLUMNS = 2
private const val SINGLE_IMAGE_RATIO = 4f / 3f
private const val GRID_IMAGE_RATIO = 1f
private val FallbackGlyph = 20.dp
private val FallbackPad = 12.dp
private val SectionGap = 6.dp
private val PreviewMaxWidth = 320.dp
private val PreviewMaxHeight = 240.dp
private val PreviewPadding = 12.dp
private val ViewerPadding = 8.dp
private const val SEPARATOR = " · "
private const val NO_EXTENSION = ""

/**
 * The files of a sent message: pictures as their previews in a grid (tap for the whole picture), everything else as the
 * design system's [SentFiles] with its kind and size. Older messages' inline text files open onto their text.
 */
@Composable
fun MessageAttachments(files: List<Attachment>, modifier: Modifier = Modifier, phone: Boolean = false) {
    val images = files.filter { it.id != null && it.kind == AttachmentKind.Image }
    val others = files.filterNot { it.id != null && it.kind == AttachmentKind.Image }
    var viewing by remember { mutableStateOf<Attachment?>(null) }
    var reading by rememberSaveable { mutableStateOf<String?>(null) }
    Column(modifier.fillMaxWidth(), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        if (images.isNotEmpty()) ImageGrid(images, onOpen = { viewing = it })
        if (others.isNotEmpty()) {
            SentFiles(
                others.map { file ->
                    SentFileItem(
                        name = file.name,
                        meta = fileMeta(file),
                        onOpen = file.text?.let { { reading = if (reading == file.name) null else file.name } },
                    )
                },
                phone = phone,
            )
        }
        others.firstOrNull { it.name == reading && it.text != null }?.text?.let { InlineText(it) }
    }
    viewing?.let { image -> ImageViewer(image, onClose = { viewing = null }) }
}

/** "PDF · 4.2 KB": the file's kind from its name, and its size. */
@Composable
private fun fileMeta(file: Attachment): String {
    val kind = file.name.substringAfterLast('.', NO_EXTENSION).uppercase().ifEmpty { stringResource(Res.string.file_kind_file) }
    val size = file.size ?: file.text?.encodeToByteArray()?.size?.toLong()
    return listOfNotNull(kind, size?.let(::formatBytes)).joinToString(SEPARATOR)
}

@Composable
private fun InlineText(text: String) {
    DsText(
        text,
        Ds.mono,
        Ds.text,
        Modifier
            .widthIn(max = PreviewMaxWidth)
            .heightIn(max = PreviewMaxHeight)
            .clip(DsShapes.sm)
            .background(Ds.surface2)
            .verticalScroll(rememberScrollState())
            .horizontalScroll(rememberScrollState())
            .padding(PreviewPadding),
    )
}

@Composable
private fun ImageGrid(images: List<Attachment>, onOpen: (Attachment) -> Unit) {
    Column(Modifier.widthIn(max = ImagesMaxWidth).clip(DsShapes.md), verticalArrangement = Arrangement.spacedBy(ImageGap)) {
        if (images.size == 1) {
            AttachedImage(images.single(), SINGLE_IMAGE_RATIO, Modifier.fillMaxWidth(), onOpen)
        } else {
            images.chunked(GRID_COLUMNS).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(ImageGap)) {
                    row.forEach { AttachedImage(it, GRID_IMAGE_RATIO, Modifier.weight(1f), onOpen) }
                    // An odd last image keeps its column's width.
                    repeat(GRID_COLUMNS - row.size) { Box(Modifier.weight(1f)) }
                }
            }
        }
    }
}

@Composable
private fun AttachedImage(image: Attachment, ratio: Float, modifier: Modifier, onOpen: (Attachment) -> Unit) {
    val bitmap = rememberPreview(image.id)
    val openLabel = stringResource(Res.string.attachment_open, image.name)
    Box(
        modifier
            .aspectRatio(ratio)
            .background(Ds.surface2)
            .dsOutline(Ds.border, DsShapes.xs2)
            .semantics { contentDescription = openLabel }
            .clickable(role = Role.Image, onClickLabel = openLabel) { onOpen(image) },
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(bitmap, contentDescription = image.name, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
        } else {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(SectionGap), modifier = Modifier.padding(FallbackPad)) {
                DsIcon(Lucide.Image, FallbackGlyph, Ds.text3)
                DsText(image.name, Ds.label, Ds.text3, singleLine = true)
            }
        }
    }
}

/** The preview of the attachment [id], decoded; null while loading or when it can't be had. */
@Composable
private fun rememberPreview(id: String?): ImageBitmap? {
    val load = LocalAttachmentPreviews.current
    val bitmap by produceState<ImageBitmap?>(null, id) {
        val bytes = id?.let { load(it) } ?: return@produceState
        value = runCatching { bytes.decodeToImageBitmap() }.getOrNull()
    }
    return bitmap
}

/** The whole picture over the chat, on the pen's overlay; its preview stands in until (and if) the full file is loaded. */
@Composable
private fun ImageViewer(image: Attachment, onClose: () -> Unit) {
    val bitmap = rememberPreview(image.id)
    Dialog(onDismissRequest = onClose, properties = DialogProperties(usePlatformDefaultWidth = false)) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Ds.overlay)
                .clickable(onClickLabel = stringResource(Res.string.attachment_close), onClick = onClose)
                .safeDrawingPadding(),
            contentAlignment = Alignment.Center,
        ) {
            if (bitmap != null) {
                Image(bitmap, contentDescription = image.name, contentScale = ContentScale.Fit, modifier = Modifier.fillMaxWidth())
            } else {
                DsText(image.name, Ds.body, Ds.text)
            }
            DsIconButton(Lucide.X, stringResource(Res.string.attachment_close_image), onClose, Modifier.align(Alignment.TopEnd).padding(ViewerPadding), variant = DsIconButtonVariant.Outline)
        }
    }
}

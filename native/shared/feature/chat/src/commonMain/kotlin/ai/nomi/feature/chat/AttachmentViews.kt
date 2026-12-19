package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.nvImgOutline
import ai.nomi.designsystem.v4.tabular
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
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
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import org.jetbrains.compose.resources.decodeToImageBitmap

private val ImagesMaxWidth = 280.dp
private val ImageGap = 4.dp
private const val GRID_COLUMNS = 2
private const val SINGLE_IMAGE_RATIO = 4f / 3f
private const val GRID_IMAGE_RATIO = 1f
private val FallbackGlyph = 20.dp
private val FallbackPad = 12.dp
private val SectionGap = 6.dp
private val CardGapPhone = 6.dp
private val CardGapDesk = 8.dp
private val GridMaxPhone = 280.dp
private val GridMaxDesk = 448.dp
private val SingleCardMaxPhone = 240.dp
private val SingleCardMaxDesk = 220.dp
private val PreviewMaxWidth = 320.dp
private val PreviewMaxHeight = 240.dp
private val PreviewPadding = 12.dp
private val ViewerPadding = 12.dp
private val CloseSizeDesk = 36.dp
private val CloseSizeCoarse = 44.dp
private const val SEPARATOR = " · "
private const val FILE_KIND = "File"
private const val NO_EXTENSION = ""

/**
 * The files of a sent message: pictures as outlined previews in a grid (tap for the whole picture), everything else as v4
 * file cards with kind and tabular size. Older messages' inline text files open onto their text.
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
            V4SentFiles(
                files = others,
                phone = phone,
                onToggleInline = { name -> reading = if (reading == name) null else name },
            )
        }
        others.firstOrNull { it.name == reading && it.text != null }?.text?.let { InlineText(it) }
    }
    viewing?.let { image -> ImageViewer(image, onClose = { viewing = null }) }
}

private fun fileMeta(file: Attachment): String {
    val kind = file.name.substringAfterLast('.', NO_EXTENSION).uppercase().ifEmpty { FILE_KIND }
    val size = file.size ?: file.text?.encodeToByteArray()?.size?.toLong()
    return listOfNotNull(kind, size?.let(::formatBytes)).joinToString(SEPARATOR)
}

@Composable
private fun V4SentFiles(
    files: List<Attachment>,
    phone: Boolean,
    onToggleInline: (String) -> Unit,
) {
    val grid = files.size > 1
    val gap = if (phone) CardGapPhone else CardGapDesk
    val gridMax = if (phone) GridMaxPhone else GridMaxDesk
    Column(
        modifier = (if (grid) Modifier.widthIn(max = gridMax).fillMaxWidth() else Modifier)
            .semantics { contentDescription = "Sent files" },
        verticalArrangement = Arrangement.spacedBy(gap),
        horizontalAlignment = Alignment.End,
    ) {
        if (grid) {
            files.chunked(GRID_COLUMNS).forEach { pair ->
                Row(
                    Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(gap),
                ) {
                    pair.forEach { file ->
                        V4SentFileCard(
                            file = file,
                            phone = phone,
                            onOpen = file.text?.let { { onToggleInline(file.name) } },
                            modifier = Modifier.weight(1f).fillMaxHeight(),
                        )
                    }
                }
            }
        } else {
            files.forEach { file ->
                V4SentFileCard(
                    file = file,
                    phone = phone,
                    onOpen = file.text?.let { { onToggleInline(file.name) } },
                    modifier = Modifier.widthIn(max = if (phone) SingleCardMaxPhone else SingleCardMaxDesk),
                )
            }
        }
    }
}

@Composable
private fun V4SentFileCard(
    file: Attachment,
    phone: Boolean,
    onOpen: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    val tileSize = if (phone) 32.dp else 28.dp
    Row(
        modifier
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .then(
                if (onOpen != null) {
                    Modifier
                        .clickable(role = Role.Button, onClick = onOpen)
                        .semantics { contentDescription = "Open ${file.name}" }
                } else {
                    Modifier
                },
            )
            .padding(horizontal = 10.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(tileSize)
                .clip(NvShapes.sm)
                .background(Nv.surface2, NvShapes.sm),
            contentAlignment = Alignment.Center,
        ) {
            DsIcon(Lucide.FileText, 14.dp, Nv.text2)
        }
        Column(Modifier.weight(1f, fill = false), verticalArrangement = Arrangement.spacedBy(1.dp)) {
            BasicText(
                text = file.name,
                style = NvType.monoSm.copy(color = Nv.text),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            BasicText(
                text = fileMeta(file),
                style = NvType.meta.tabular().copy(color = Nv.text3),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun InlineText(text: String) {
    BasicText(
        text = text,
        style = NvType.monoSm.copy(color = Nv.text),
        modifier = Modifier
            .widthIn(max = PreviewMaxWidth)
            .heightIn(max = PreviewMaxHeight)
            .clip(NvShapes.sm)
            .background(Nv.surface2, NvShapes.sm)
            .border(1.dp, Nv.border, NvShapes.sm)
            .verticalScroll(rememberScrollState())
            .horizontalScroll(rememberScrollState())
            .padding(PreviewPadding),
    )
}

@Composable
private fun ImageGrid(images: List<Attachment>, onOpen: (Attachment) -> Unit) {
    Column(
        Modifier.widthIn(max = ImagesMaxWidth).clip(NvShapes.lg),
        verticalArrangement = Arrangement.spacedBy(ImageGap),
    ) {
        if (images.size == 1) {
            AttachedImage(images.single(), SINGLE_IMAGE_RATIO, Modifier.fillMaxWidth(), onOpen)
        } else {
            images.chunked(GRID_COLUMNS).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(ImageGap)) {
                    row.forEach { AttachedImage(it, GRID_IMAGE_RATIO, Modifier.weight(1f), onOpen) }
                    repeat(GRID_COLUMNS - row.size) { Box(Modifier.weight(1f)) }
                }
            }
        }
    }
}

@Composable
private fun AttachedImage(image: Attachment, ratio: Float, modifier: Modifier, onOpen: (Attachment) -> Unit) {
    val bitmap = rememberPreview(image.id)
    Box(
        modifier
            .aspectRatio(ratio)
            .nvImgOutline(NvShapes.sm)
            .background(Nv.surface2)
            .semantics { contentDescription = "Open ${image.name}" }
            .clickable(role = Role.Image, onClickLabel = "Open ${image.name}") { onOpen(image) },
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(bitmap, contentDescription = image.name, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
        } else {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(SectionGap),
                modifier = Modifier.padding(FallbackPad),
            ) {
                DsIcon(Lucide.Image, FallbackGlyph, Nv.text3)
                BasicText(
                    text = image.name,
                    style = NvType.meta.copy(color = Nv.text3),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun rememberPreview(id: String?): ImageBitmap? {
    val load = LocalAttachmentPreviews.current
    val bitmap by produceState<ImageBitmap?>(null, id) {
        val bytes = id?.let { load(it) } ?: return@produceState
        value = runCatching { bytes.decodeToImageBitmap() }.getOrNull()
    }
    return bitmap
}

@Composable
private fun ImageViewer(image: Attachment, onClose: () -> Unit) {
    val bitmap = rememberPreview(image.id)
    val closeSize = if (isPhoneLayout() || NomiTheme.coarsePointer) CloseSizeCoarse else CloseSizeDesk
    Dialog(onDismissRequest = onClose, properties = DialogProperties(usePlatformDefaultWidth = false)) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Nv.bg.copy(alpha = 0.94f))
                .clickable(onClickLabel = "Close", onClick = onClose)
                .safeDrawingPadding(),
            contentAlignment = Alignment.Center,
        ) {
            if (bitmap != null) {
                Image(bitmap, contentDescription = image.name, contentScale = ContentScale.Fit, modifier = Modifier.fillMaxWidth())
            } else {
                BasicText(image.name, style = NvType.body.copy(color = Nv.text))
            }
            Box(
                Modifier
                    .align(Alignment.TopEnd)
                    .padding(ViewerPadding)
                    .size(closeSize)
                    .clip(NvShapes.sm)
                    .background(Nv.elevated, NvShapes.sm)
                    .border(1.dp, Nv.borderStrong, NvShapes.sm)
                    .clickable(role = Role.Button, onClick = onClose)
                    .semantics { contentDescription = "Close image" },
                contentAlignment = Alignment.Center,
            ) {
                DsIcon(Lucide.X, 16.dp, Nv.text)
            }
        }
    }
}

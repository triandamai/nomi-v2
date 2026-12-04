package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.chat.AttachmentImage
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import ai.nomi.designsystem.i18n.describedAs
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_cancel_upload
import ai.nomi.designsystem.resources.ds_close
import ai.nomi.designsystem.resources.ds_fix_images
import ai.nomi.designsystem.resources.ds_fix_images_phone
import ai.nomi.designsystem.resources.ds_kind_private
import ai.nomi.designsystem.resources.ds_open_named
import ai.nomi.designsystem.resources.ds_remove
import ai.nomi.designsystem.resources.ds_remove_named
import ai.nomi.designsystem.resources.ds_retry
import ai.nomi.designsystem.resources.ds_retry_named
import ai.nomi.designsystem.resources.ds_retry_or_remove
import ai.nomi.designsystem.resources.ds_sent_files
import ai.nomi.designsystem.resources.ds_switch_model
import ai.nomi.designsystem.resources.ds_text_only
import org.jetbrains.compose.resources.stringResource

// Chat responses -> Attachment / Uploading, Ready, Failed, Rejected and Model Warning, Chat / User / With Files, and the Shared link's
// private files (frontend-new `ds/thread` ComposerFile, SentFiles, FileNote, FileSheetHeader, ModelFix). The viewers and the vision
// model menu are in FileViewers.kt. Sizes are the web's, in dp. There is no image loader here: a picture given only as a URL draws
// the web's frame (surface-2, rounded, outlined), never a made-up image.

internal const val FILE_CHIP_BOX_TAG = "file-chip-box"
internal const val FILE_THUMB_TAG = "file-chip-thumb"
internal val FILE_CLOSE_LABEL: String
    @Composable get() = stringResource(Res.string.ds_close)
internal const val FILE_SPINNER_TAG = "file-chip-spinner"

private val RETRY_LABEL: String
    @Composable get() = stringResource(Res.string.ds_retry)
private val REMOVE_LABEL: String
    @Composable get() = stringResource(Res.string.ds_remove)
private val FIX_LABEL: String
    @Composable get() = stringResource(Res.string.ds_fix_images)
private val FIX_PHONE_LABEL: String
    @Composable get() = stringResource(Res.string.ds_fix_images_phone)
private val SWITCH_MODEL_LABEL: String
    @Composable get() = stringResource(Res.string.ds_switch_model)
private val TEXT_ONLY_LABEL: String
    @Composable get() = stringResource(Res.string.ds_text_only)

internal const val PERCENT = 100
private const val BYTES_PER_STEP = 1024L
private const val ONE_PLACE = 1
private const val NO_PLACES = 0
private const val ONE_PLACE_SCALE = 10.0
private const val SMALL_FRACTION_LIMIT = 10
private const val PAIR = 2

private val ChipPadStart = 10.dp
private val ChipPadEnd = 8.dp
private val ChipPadY = 6.dp
private val ChipGap = 10.dp
private val ChipUploadingWidth = 250.dp
private val ChipIcon = 16.dp
private val ChipThumb = 28.dp
private val ChipPictureSide = 44.dp
private val ChipBadge = 20.dp
private val ChipBadgeGlyph = 12.dp
private val ChipBadgeOut = 6.dp
private val ChipRemoveGlyph = 14.dp
private val ChipRemovePad = 2.dp
private val ChipMoreSide = 24.dp
private val ChipActionsStart = 6.dp
private val ChipActionsEnd = 2.dp
private val ChipActionsGap = 12.dp
private val ChipWarnGap = 4.dp
private val ChipWarnIcon = 12.dp
private val ChipTextGap = 1.dp
private val ChipUploadGap = 4.dp
private val ChipBar = 3.dp
private val ChipRing = 2.dp
private val IconRingOffset = 1.dp

private val NoteGap = 6.dp
private val NoteIcon = 12.dp

private val SheetGrabberBox = 20.dp
private val SheetGrabberWidth = 36.dp
private val SheetGrabberHeight = 5.dp
private val SheetHeadStart = 16.dp
private val SheetHeadTop = 2.dp
private val SheetHeadBottom = 12.dp
private val SheetHeadGap = 12.dp
private val SheetHeadLines = 2.dp
private val SheetClose = 30.dp

private val FixGap = 8.dp
private val FixPad = 4.dp
private val FixIcon = 12.dp
private val FixButtonPadX = 6.dp
private val FixButtonPadY = 2.dp
private val FixPillHeight = 32.dp
private val FixPillPadSwitch = 15.dp
private val FixPillPadText = 16.dp
private val FixPhoneLines = 6.dp
private val FixRing = 2.dp

private val SentDeskGap = 8.dp
private val SentPhoneGap = 6.dp
private val SentDeskGrid = 408.dp
private val SentPhoneGrid = 288.dp
private val SentDeskCard = 200.dp
private val SentPhoneCard = 240.dp
private val SentDeskTile = 28.dp
private val SentPhoneTile = 32.dp
private val SentDeskTileGlyph = 14.dp
private val SentPhoneTileGlyph = 16.dp
private val SentDeskPadX = 10.dp
private val SentDeskPadY = 8.dp
private val SentPhonePadX = 12.dp
private val SentPhonePadY = 10.dp
private val SentCardGap = 10.dp
private val SentLines = 1.dp
private val SentPictureWidth = 88.dp
private val SentPictureHeight = 52.dp
private val SentGridPictureDesk = 144.dp
private val SentGridPictureOnPhone = 128.dp
private val SentGridPictureMin = 52.dp
private val SentRing = 2.dp
private val SentRingOffset = 2.dp

/**
 * A file of a chat as the app holds it: its [name], size in bytes, MIME type and, for a picture, where to look at it. The pen's
 * pieces take the words it writes ([meta]) rather than the file itself.
 */
data class ThreadFile(val name: String, val sizeBytes: Long, val mime: String, val previewUrl: String?) {
    val isImage: Boolean get() = mime.startsWith("image/")

    /** "PDF", "JPG": the extension in capitals, else the kind in the MIME type. */
    val kind: String get() = (name.substringAfterLast('.', "").takeIf { name.lastIndexOf('.') > 0 } ?: mime.substringAfter('/', mime)).uppercase()

    /** "PDF · 4,2 MB": what the pen writes under a file's name. */
    fun meta(): String = "$kind · ${formatFileSize(sizeBytes)}"

    /** The same file as a card in a sent message. */
    @Composable
    fun sentItem(locked: Boolean = false, onOpen: (() -> Unit)? = null) =
        SentFileItem(name, if (locked) stringResource(Res.string.ds_kind_private, kind) else meta(), if (isImage) previewUrl else null, locked, onOpen)
}

private fun decimal(value: Double, places: Int): String {
    val scale = if (places == NO_PLACES) 1.0 else ONE_PLACE_SCALE
    val rounded = (value * scale).roundToInt() / scale
    return (if (rounded == rounded.toLong().toDouble()) rounded.toLong().toString() else rounded.toString()).replace('.', ',')
}

/** "4,2 MB", "18 KB": sizes with a decimal comma, as the pen writes them. */
fun formatFileSize(bytes: Long): String {
    val mb = BYTES_PER_STEP * BYTES_PER_STEP
    return when {
        bytes < BYTES_PER_STEP -> "$bytes B"
        bytes < mb -> "${decimal(bytes.toDouble() / BYTES_PER_STEP, if (bytes < SMALL_FRACTION_LIMIT * BYTES_PER_STEP) ONE_PLACE else NO_PLACES)} KB"
        else -> "${decimal(bytes.toDouble() / mb, if (bytes < SMALL_FRACTION_LIMIT * mb) ONE_PLACE else NO_PLACES)} MB"
    }
}

/** A pen type role in the mono family (`font-mono text-ui`). */
@Composable
internal fun monoStyle(base: TextStyle): TextStyle = base.copy(fontFamily = NomiTheme.families.mono)

/** The keyboard ring of a small control inside a chip. */
@Composable
private fun Modifier.chipRing(shape: Shape): Modifier {
    var focused by remember { mutableStateOf(false) }
    return this.dsFocusRing(focused, shape, Ds.focus, ChipRing, IconRingOffset).onFocusChanged { focused = it.isFocused }
}

/** A square icon button the file pieces share: [side] drawn (44 on a finger), a [glyph] in [tint], surface-2 under the pointer. */
@Composable
internal fun FileIconButton(
    icon: NomiGlyph,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    shape: Shape = DsShapes.sm,
    tint: Color = Ds.text3,
    fill: Color = Color.Transparent,
    side: Dp = SheetClose,
    glyph: Dp = ChipIcon,
    enabled: Boolean = true,
) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }
    val lit = enabled && hovered
    val square = targetHeight(side)
    Box(
        modifier
            .size(square)
            .dsFocusRing(focused, shape, Ds.focus, ChipRing, IconRingOffset)
            .clip(shape)
            .background(if (lit) Ds.surface2 else fill)
            .onFocusChanged { focused = it.isFocused }
            .hoverable(interaction)
            .clickable(interaction, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { DsIcon(icon, glyph, if (lit) Ds.text else tint) }
}

// ComposerFile

/** What became of a file in the composer. */
enum class FileStatus { Uploading, Ready, Failed, Rejected, Warning }

/**
 * One file in the composer, whatever became of it (UX contract audit-chat-files, G3, G4, G6). Uploading shows the real bytes sent over a
 * 3 track and Cancel (with no [progress] to show, a spinner in the icon's place and no track); ready the type and size; failed the reason in danger with Retry and Remove (on a phone the ⋯ that opens the file's
 * sheet, [onMore]); rejected why it can't be read, and Remove; warning the picture's 28 thumb and which model can't see it.
 * [thumb] is a picture's own preview: with no loader here only its being there matters, the frame is what is drawn.
 * Every chip is 43 high. Each is one stop for the keyboard: Backspace or Delete on it removes the file.
 */
@Composable
fun ComposerFile(
    name: String,
    status: FileStatus,
    detail: String,
    modifier: Modifier = Modifier,
    progress: Float? = null,
    thumb: String? = null,
    phone: Boolean = false,
    onRetry: (() -> Unit)? = null,
    onRemove: (() -> Unit)? = null,
    onMore: (() -> Unit)? = null,
    onPreview: (() -> Unit)? = null,
) {
    var focused by remember { mutableStateOf(false) }
    var within by remember { mutableStateOf(false) }
    val hover = remember { MutableInteractionSource() }
    val hovered by hover.collectIsHoveredAsState()
    DsHitArea { Box(
        modifier
            .dsFocusRing(focused, DsShapes.sm, Ds.focus, ChipRing, ChipRing)
            .hoverable(hover)
            .onFocusChanged { focused = it.isFocused; within = it.hasFocus }
            .onKeyEvent { event ->
                val removes = event.type == KeyEventType.KeyDown && (event.key == Key.Backspace || event.key == Key.Delete)
                if (removes && onRemove != null) { onRemove(); true } else false
            }
            .focusable()
            .semantics { contentDescription = name },
    ) {
        when {
            status == FileStatus.Ready && thumb != null && onPreview != null ->
                PreviewPicture(name, hovered || within || NomiTheme.coarsePointer, onPreview, onRemove)
            status == FileStatus.Ready && thumb != null -> AttachmentImage(name, onRemove = onRemove) {}
            else -> ChipBox(name, status, detail, progress, thumb, phone, onRetry, onRemove, onMore, onPreview)
        }
    } }
}

/** A ready picture that opens its preview: a 44 square button, its remove badge on the pointer, focus or a finger. */
@Composable
private fun PreviewPicture(name: String, badge: Boolean, onPreview: () -> Unit, onRemove: (() -> Unit)?) {
    Box(Modifier.size(ChipPictureSide)) {
        Box(
            Modifier
                .size(ChipPictureSide)
                .chipRing(DsShapes.sm)
                .clip(DsShapes.sm)
                .background(Ds.surface2)
                .dsOutline(Ds.borderStrong)
                .clickable(role = Role.Button, onClick = onPreview)
                .describedAs(Res.string.ds_open_named, name),
        )
        if (onRemove != null && badge) {
            Box(
                Modifier
                    .align(Alignment.TopEnd)
                    .offset(ChipBadgeOut, -ChipBadgeOut)
                    .size(ChipBadge)
                    .chipRing(DsShapes.full)
                    .clip(DsShapes.full)
                    .background(Ds.surface)
                    .border(Hairline, Ds.borderStrong, DsShapes.full)
                    .clickable(role = Role.Button, onClick = onRemove)
                    .describedAs(Res.string.ds_remove_named, name),
                contentAlignment = Alignment.Center,
            ) { DsIcon(Lucide.X, ChipBadgeGlyph, Ds.text2) }
        }
    }
}

@Composable
private fun ChipBox(
    name: String,
    status: FileStatus,
    detail: String,
    progress: Float?,
    thumb: String?,
    phone: Boolean,
    onRetry: (() -> Unit)?,
    onRemove: (() -> Unit)?,
    onMore: (() -> Unit)?,
    onPreview: (() -> Unit)?,
) {
    val failed = status == FileStatus.Failed || status == FileStatus.Rejected
    val fill = when {
        status == FileStatus.Warning -> Ds.warningBg
        failed -> Ds.dangerBg
        else -> Ds.surface
    }
    val edge = if (failed) Ds.dangerBorder else Ds.borderStrong
    Row(
        Modifier
            .testTag(FILE_CHIP_BOX_TAG)
            .then(if (status == FileStatus.Uploading) Modifier.width(ChipUploadingWidth) else Modifier)
            .clip(DsShapes.sm)
            .background(fill)
            .dsOutline(edge)
            .padding(start = ChipPadStart, end = ChipPadEnd, top = ChipPadY, bottom = ChipPadY),
        horizontalArrangement = Arrangement.spacedBy(ChipGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onPreview != null) {
            Row(
                Modifier.weight(1f, fill = false).chipRing(DsShapes.xs).clickable(role = Role.Button, onClick = onPreview).describedAs(Res.string.ds_open_named, name),
                horizontalArrangement = Arrangement.spacedBy(ChipGap),
                verticalAlignment = Alignment.CenterVertically,
            ) { ChipBody(name, status, detail, progress, thumb) }
        } else {
            ChipBody(name, status, detail, progress, thumb)
        }
        when {
            status == FileStatus.Uploading || status == FileStatus.Ready || status == FileStatus.Warning ->
                if (onRemove != null) RemoveX(if (status == FileStatus.Uploading) stringResource(Res.string.ds_cancel_upload, name) else stringResource(Res.string.ds_remove_named, name), onRemove)
            phone && onMore != null -> Box(
                Modifier
                    .size(ChipMoreSide)
                    .chipRing(DsShapes.xs)
                    .clip(DsShapes.xs)
                    .clickable(role = Role.Button, onClick = onMore)
                    .describedAs(Res.string.ds_retry_or_remove, name),
                contentAlignment = Alignment.Center,
            ) { DsIcon(Lucide.Ellipsis, ChipIcon, Ds.text2) }
            else -> Row(
                Modifier.padding(start = ChipActionsStart, end = ChipActionsEnd),
                horizontalArrangement = Arrangement.spacedBy(ChipActionsGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (status == FileStatus.Failed && onRetry != null) ChipAction(RETRY_LABEL, stringResource(Res.string.ds_retry_named, name), Ds.text, FontWeight.Medium, onRetry)
                if (onRemove != null) ChipAction(REMOVE_LABEL, stringResource(Res.string.ds_remove_named, name), Ds.text2, null, onRemove)
            }
        }
    }
}

@Composable
private fun ChipAction(label: String, description: String, color: Color, weight: FontWeight?, onClick: () -> Unit) {
    Box(
        Modifier
            .chipRing(DsShapes.xs)
            .clip(DsShapes.xs)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = description },
        contentAlignment = Alignment.Center,
    ) { DsText(label, Ds.caption, color, weight = weight) }
}

@Composable
private fun RemoveX(label: String, onClick: () -> Unit) {
    Box(
        Modifier
            .size(ChipRemoveGlyph + ChipRemovePad * PAIR)
            .chipRing(DsShapes.xs)
            .clip(DsShapes.xs)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { DsIcon(Lucide.X, ChipRemoveGlyph, Ds.text2) }
}

@Composable
private fun RowScope.ChipBody(name: String, status: FileStatus, detail: String, progress: Float?, thumb: String?) {
    val failed = status == FileStatus.Failed || status == FileStatus.Rejected
    when {
        status == FileStatus.Warning && thumb != null -> Box(
            Modifier.testTag(FILE_THUMB_TAG).size(ChipThumb).clip(DsShapes.xs).background(Ds.surface2).dsOutline(Ds.borderStrong, DsShapes.xs),
        )
        failed -> DsIcon(if (status == FileStatus.Rejected) Lucide.FileX else Lucide.Alert, ChipIcon, Ds.danger)
        // No byte count to show: the spinner says it's going, and no bar pretends to fill.
        status == FileStatus.Uploading && progress == null -> DsSpinner(ChipIcon, Ds.text2, Modifier.testTag(FILE_SPINNER_TAG))
        else -> DsIcon(Lucide.FileText, ChipIcon, Ds.text2)
    }
    val uploading = status == FileStatus.Uploading
    val measured = uploading && progress != null
    Column(
        if (uploading) Modifier.weight(1f) else Modifier.weight(1f, fill = false),
        verticalArrangement = Arrangement.spacedBy(if (uploading) ChipUploadGap else ChipTextGap),
    ) {
        DsText(name, Ds.mono, Ds.text, singleLine = true)
        if (measured) {
            val percent = ((progress ?: 0f).coerceIn(0f, 1f) * PERCENT).roundToInt()
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(ChipBar)
                    .clip(DsShapes.xs)
                    .background(Ds.surface2)
                    .semantics { contentDescription = name; progressBarRangeInfo = ProgressBarRangeInfo(percent.toFloat(), 0f..PERCENT.toFloat()) },
            ) { Box(Modifier.fillMaxWidth(percent / PERCENT.toFloat()).fillMaxHeight().clip(DsShapes.xs).background(Ds.accent)) }
        }
        if (status == FileStatus.Warning) {
            Row(horizontalArrangement = Arrangement.spacedBy(ChipWarnGap), verticalAlignment = Alignment.CenterVertically) {
                DsIcon(Lucide.TriangleAlert, ChipWarnIcon, Ds.warning)
                DsText(detail, Ds.label, Ds.warning, Modifier.weight(1f, fill = false), singleLine = true)
            }
        } else {
            DsText(detail, Ds.label, if (failed) Ds.danger else Ds.text3, singleLine = true)
        }
    }
}

// FileNote

/** The side a note sits on. */
enum class FileNoteAlign { Start, End }

/**
 * A quiet line about a message's files, its 12 [icon] 6 before it in text-3: what was left out (mono), the composer's "removed · 1 file
 * ready", and a shared link's "kept the files private" (sans; 14 on a [phone]).
 */
@Composable
fun FileNote(text: String, modifier: Modifier = Modifier, icon: NomiGlyph? = null, mono: Boolean = false, phone: Boolean = false, align: FileNoteAlign = FileNoteAlign.Start) {
    val end = align == FileNoteAlign.End
    val style = when {
        mono -> Ds.label
        phone -> Ds.ui
        else -> Ds.caption
    }
    Row(
        modifier.then(if (end) Modifier.fillMaxWidth() else Modifier),
        horizontalArrangement = Arrangement.spacedBy(NoteGap, if (end) Alignment.End else Alignment.Start),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null) DsIcon(icon, NoteIcon, Ds.text3)
        DsText(text, if (end) style.copy(textAlign = TextAlign.End) else style, Ds.text3, Modifier.weight(1f, fill = end))
    }
}

// FileSheetHeader

/**
 * The top of a file's sheet: the Mobile Sheet Header's grabber, padding and round close, the file's [name] in mono (15, semibold) and what
 * happened to it, [reason], in danger mono under it.
 */
@Composable
fun FileSheetHeader(name: String, reason: String, onClose: () -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth()) {
        Box(Modifier.fillMaxWidth().height(SheetGrabberBox), contentAlignment = Alignment.Center) {
            Box(Modifier.width(SheetGrabberWidth).height(SheetGrabberHeight).clip(DsShapes.full).background(Ds.borderStrong))
        }
        Row(
            Modifier.fillMaxWidth().padding(start = SheetHeadStart, end = SheetHeadStart, top = SheetHeadTop, bottom = SheetHeadBottom),
            horizontalArrangement = Arrangement.spacedBy(SheetHeadGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(SheetHeadLines)) {
                DsText(name, monoStyle(Ds.body), Ds.text, Modifier.semantics { heading() }, singleLine = true, weight = FontWeight.SemiBold)
                DsText(reason, Ds.label, Ds.danger, singleLine = true)
            }
            FileIconButton(Lucide.X, FILE_CLOSE_LABEL, onClose, shape = DsShapes.full, tint = Ds.text2, fill = Ds.surface2)
        }
    }
}

// ModelFix

/**
 * The line over the composer's toolbar when the model in use can't see a picture that's attached: a warning that says the two ways on,
 * Switch model and Send text only. On a desktop one row; on a phone the line, then the two as 32 pills. [focus] puts focus on Switch
 * model as the line appears; [switchFocus] lets the menu give focus back to it.
 */
@Composable
fun ModelFix(
    onSwitch: () -> Unit,
    onTextOnly: () -> Unit,
    modifier: Modifier = Modifier,
    phone: Boolean = false,
    focus: Boolean = false,
    switchFocus: FocusRequester = remember { FocusRequester() },
) {
    LaunchedEffect(focus) { if (focus) switchFocus.requestFocus() }
    if (phone) {
        Column(modifier.fillMaxWidth().padding(horizontal = FixPad), verticalArrangement = Arrangement.spacedBy(FixGap)) {
            Row(horizontalArrangement = Arrangement.spacedBy(FixPhoneLines), verticalAlignment = Alignment.CenterVertically) {
                DsIcon(Lucide.TriangleAlert, FixIcon, Ds.warning)
                DsText(FIX_PHONE_LABEL, Ds.caption, Ds.text2)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(FixGap)) {
                FixPill(SWITCH_MODEL_LABEL, Ds.text, FixPillPadSwitch, true, onSwitch, Modifier.focusRequester(switchFocus))
                FixPill(TEXT_ONLY_LABEL, Ds.text2, FixPillPadText, false, onTextOnly)
            }
        }
    } else {
        Row(modifier.fillMaxWidth().padding(horizontal = FixPad), horizontalArrangement = Arrangement.spacedBy(FixGap), verticalAlignment = Alignment.CenterVertically) {
            DsIcon(Lucide.TriangleAlert, FixIcon, Ds.warning)
            DsText(FIX_LABEL, Ds.caption, Ds.text2, Modifier.weight(1f))
            FixButton(SWITCH_MODEL_LABEL, Ds.text, FontWeight.Medium, onSwitch, Modifier.focusRequester(switchFocus))
            FixButton(TEXT_ONLY_LABEL, Ds.text2, null, onTextOnly)
        }
    }
}

@Composable
private fun FixButton(label: String, color: Color, weight: FontWeight?, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }
    Box(
        modifier
            .heightIn(min = targetHeight(0.dp))
            .dsFocusRing(focused, DsShapes.sm, Ds.focus, FixRing)
            .clip(DsShapes.sm)
            .background(if (hovered && weight != null) Ds.surface2 else Color.Transparent)
            .onFocusChanged { focused = it.isFocused }
            .hoverable(interaction)
            .clickable(interaction, indication = null, role = Role.Button, onClick = onClick)
            .padding(horizontal = FixButtonPadX, vertical = FixButtonPadY),
        contentAlignment = Alignment.Center,
    ) { DsText(label, Ds.caption, if (hovered && weight == null) Ds.text else color, weight = weight) }
}

@Composable
private fun FixPill(label: String, color: Color, padX: Dp, outlined: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    var focused by remember { mutableStateOf(false) }
    Box(
        modifier
            .height(targetHeight(FixPillHeight))
            .dsFocusRing(focused, DsShapes.full, Ds.focus, FixRing)
            .clip(DsShapes.full)
            .then(if (outlined) Modifier.border(Hairline, Ds.borderStrong, DsShapes.full) else Modifier)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = padX),
        contentAlignment = Alignment.Center,
    ) { DsText(label, Ds.ui, color, weight = FontWeight.Medium) }
}

// SentFiles

/** A file a sent message went with. [image] is a picture's source; [locked] a file viewers can't open (a shared link). */
data class SentFileItem(
    val name: String,
    /** "PDF · 4,2 MB", or "PDF · private" on a shared link. */
    val meta: String,
    val image: String? = null,
    val locked: Boolean = false,
    /** Opens it (the viewer, the photo, or a download); without it the file is only named. */
    val onOpen: (() -> Unit)? = null,
)

/** The side a message's files sit on. */
enum class SentFilesAlign { Start, End }

/**
 * The files a message went with, over its bubble, right-aligned 8 apart. Each is a 200 card with its 28 tile (the file's icon, or the lock
 * when viewers can't open it), the name in mono over its meta; a picture its frame. More than one make a 2-column grid; an odd last
 * file spans both. On a [phone] the cards are 240 with the 14 corners and a 32 tile, 6 apart.
 */
@Composable
fun SentFiles(files: List<SentFileItem>, modifier: Modifier = Modifier, phone: Boolean = false, align: SentFilesAlign = SentFilesAlign.End) {
    val grid = files.size > 1
    val allImages = files.isNotEmpty() && files.all { it.image != null && !it.locked }
    val gap = if (phone) SentPhoneGap else SentDeskGap
    val side = if (align == SentFilesAlign.End) Alignment.End else Alignment.Start
    Column(modifier.fillMaxWidth(), horizontalAlignment = side) {
        Column(
            (if (grid) Modifier.widthIn(max = if (phone) SentPhoneGrid else SentDeskGrid).fillMaxWidth() else Modifier)
                .describedAs(Res.string.ds_sent_files),
            verticalArrangement = Arrangement.spacedBy(gap),
            horizontalAlignment = side,
        ) {
            if (grid) {
                files.chunked(PAIR).forEach { pair ->
                    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(gap)) {
                        pair.forEach { SentFileCell(it, true, allImages, phone, Modifier.weight(1f).fillMaxHeight()) }
                    }
                }
            } else {
                files.forEach { SentFileCell(it, false, allImages, phone, Modifier) }
            }
        }
    }
}

@Composable
private fun SentFileCell(file: SentFileItem, grid: Boolean, allImages: Boolean, phone: Boolean, modifier: Modifier) {
    var focused by remember { mutableStateOf(false) }
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val onOpen = file.onOpen
    val open = stringResource(Res.string.ds_open_named, file.name)
    if (file.image != null && !file.locked) {
        val size = when {
            grid && allImages -> Modifier.fillMaxWidth().height(if (phone) SentGridPictureOnPhone else SentGridPictureDesk)
            grid -> Modifier.fillMaxWidth().fillMaxHeight().heightIn(min = SentGridPictureMin)
            else -> Modifier.size(SentPictureWidth, SentPictureHeight)
        }
        val frame = Modifier.clip(DsShapes.sm).background(Ds.surface2).dsOutline(Ds.border).then(size)
        if (onOpen != null) {
            Box(
                modifier
                    .dsFocusRing(focused, DsShapes.sm, Ds.focus, SentRing, SentRingOffset)
                    .onFocusChanged { focused = it.isFocused }
                    .clickable(role = Role.Button, onClick = onOpen)
                    .semantics { contentDescription = open },
            ) { Box(frame.semantics { contentDescription = file.name; role = Role.Image }) }
        } else {
            Box(modifier) { Box(frame.semantics { contentDescription = file.name; role = Role.Image }) }
        }
        return
    }
    val card = modifier
        .then(if (grid) Modifier.fillMaxWidth() else Modifier.width(if (phone) SentPhoneCard else SentDeskCard))
        .clip(if (phone) DsShapes.xl else DsShapes.sm)
        .background(if (onOpen != null && hovered) Ds.surface2 else Ds.surface)
        .dsOutline(Ds.border, if (phone) DsShapes.xl else DsShapes.sm)
    val pad = Modifier.padding(horizontal = if (phone) SentPhonePadX else SentDeskPadX, vertical = if (phone) SentPhonePadY else SentDeskPadY)
    if (onOpen != null) {
        Row(
            card
                .dsFocusRing(focused, if (phone) DsShapes.xl else DsShapes.sm, Ds.focus, SentRing, SentRingOffset)
                .onFocusChanged { focused = it.isFocused }
                .hoverable(interaction)
                .clickable(interaction, indication = null, role = Role.Button, onClick = onOpen)
                .semantics { contentDescription = open }
                .then(pad),
            horizontalArrangement = Arrangement.spacedBy(SentCardGap),
            verticalAlignment = Alignment.CenterVertically,
        ) { SentCardBody(file, phone) }
    } else {
        Row(card.then(pad), horizontalArrangement = Arrangement.spacedBy(SentCardGap), verticalAlignment = Alignment.CenterVertically) { SentCardBody(file, phone) }
    }
}

@Composable
private fun RowScope.SentCardBody(file: SentFileItem, phone: Boolean) {
    Box(
        Modifier.size(if (phone) SentPhoneTile else SentDeskTile).clip(if (phone) DsShapes.inner else DsShapes.xs).background(Ds.surface2),
        contentAlignment = Alignment.Center,
    ) {
        DsIcon(
            when {
                file.locked -> Lucide.Lock
                file.image != null -> Lucide.Image
                else -> Lucide.FileText
            },
            if (phone) SentPhoneTileGlyph else SentDeskTileGlyph,
            Ds.text2,
        )
    }
    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(SentLines)) {
        DsText(file.name, if (phone) monoStyle(Ds.ui) else Ds.mono, Ds.text, singleLine = true)
        DsText(file.meta, Ds.label, Ds.text3, singleLine = true)
    }
}

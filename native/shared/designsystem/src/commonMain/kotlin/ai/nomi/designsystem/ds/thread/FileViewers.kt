package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.closesOnEscape
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.ds.dsShadow
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.yield
import kotlin.math.roundToInt
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_add_vision
import ai.nomi.designsystem.resources.ds_close
import ai.nomi.designsystem.resources.ds_download
import ai.nomi.designsystem.resources.ds_download_named
import ai.nomi.designsystem.resources.ds_esc_closes_short
import ai.nomi.designsystem.resources.ds_models_providers
import ai.nomi.designsystem.resources.ds_no_vision
import ai.nomi.designsystem.resources.ds_preview_failed
import ai.nomi.designsystem.resources.ds_preview_failed_body
import ai.nomi.designsystem.resources.ds_swipe_closes
import ai.nomi.designsystem.resources.ds_switch_model
import ai.nomi.designsystem.resources.ds_text_only
import ai.nomi.designsystem.resources.ds_try_again
import ai.nomi.designsystem.resources.ds_vision_models
import ai.nomi.designsystem.resources.ds_zoom_in
import ai.nomi.designsystem.resources.ds_zoom_out
import org.jetbrains.compose.resources.stringResource
import ai.nomi.designsystem.i18n.describedAs

// Chat responses -> Chat / File Viewer (G534E), Loading, Error, Image (rCBA7), and Flow / Chat - Attachments steps 12-13: the viewers of a
// chat's files and the menu of models that can see a picture (frontend-new `ds/thread` FileViewer, PhotoViewer, VisionModelMenu).
// There is no image loader: a photo is drawn as its frame, and a file's download is a callback the screen may leave out (no button).

private val CLOSE_LABEL: String
    @Composable get() = stringResource(Res.string.ds_close)
private val ZOOM_IN_LABEL: String
    @Composable get() = stringResource(Res.string.ds_zoom_in)
private val ZOOM_OUT_LABEL: String
    @Composable get() = stringResource(Res.string.ds_zoom_out)
private val ESC_CLOSES: String
    @Composable get() = stringResource(Res.string.ds_esc_closes_short)
private val SWIPE_CLOSES: String
    @Composable get() = stringResource(Res.string.ds_swipe_closes)
private val ERROR_TITLE: String
    @Composable get() = stringResource(Res.string.ds_preview_failed)
private val ERROR_BODY: String
    @Composable get() = stringResource(Res.string.ds_preview_failed_body)
private val TRY_AGAIN: String
    @Composable get() = stringResource(Res.string.ds_try_again)
private val DOWNLOAD: String
    @Composable get() = stringResource(Res.string.ds_download)
private val SWITCH_MODEL: String
    @Composable get() = stringResource(Res.string.ds_switch_model)
private val SHEET_SUBTITLE: String
    @Composable get() = stringResource(Res.string.ds_vision_models)
private val NONE_TITLE: String
    @Composable get() = stringResource(Res.string.ds_no_vision)
private val NONE_ADD: String
    @Composable get() = stringResource(Res.string.ds_add_vision)
private val MODELS_PROVIDERS: String
    @Composable get() = stringResource(Res.string.ds_models_providers)
private val SEND_TEXT_ONLY: String
    @Composable get() = stringResource(Res.string.ds_text_only)
private const val ELAPSED_PREFIX = "· "

private val ZoomSteps = listOf(0.5f, 0.75f, 1f, 1.25f, 1.5f, 1.75f, 2f)
private const val ZOOM_START = 2

private val SWIPE_CLOSE = 80.dp
private val ViewerWidth = 440.dp
private val ViewerDeskHeader = 52.dp
private val ViewerPhoneHeader = 56.dp
private val ViewerDeskHeadStart = 16.dp
private val ViewerDeskHeadEnd = 10.dp
private val ViewerPhoneHeadStart = 16.dp
private val ViewerPhoneHeadEnd = 12.dp
private val ViewerDeskHeadGap = 10.dp
private val ViewerPhoneHeadGap = 12.dp
private val ViewerLines = 2.dp
private val ViewerFileIcon = 14.dp
private val ViewerStatusHeight = 42.dp
private val ViewerStatusPadX = 16.dp
private val ViewerStatusGap = 8.dp
private val ViewerStatusIcon = 12.dp
private val ViewerDeskPage = 16.dp
private val ViewerPhonePage = 12.dp
private val ViewerPageText = 16.dp
private val ViewerNoteEnd = 10.dp
private val ViewerNoteY = 8.dp
private val ViewerDeskErrorPad = 32.dp
private val ViewerPhoneErrorPad = 24.dp
private val ViewerErrorGap = 12.dp
private val ViewerDeskErrorIcon = 18.dp
private val ViewerPhoneErrorIcon = 20.dp
private val ViewerDeskActionsTop = 4.dp
private val ViewerPhoneActionsTop = 8.dp
private val ViewerActionsGap = 8.dp
private val ViewerPhoneButton = 46.dp
private val ViewerPhoneButtonGap = 8.dp
private val SkeletonDeskPad = 20.dp
private val SkeletonPhonePad = 16.dp
private val SkeletonDeskGap = 12.dp
private val SkeletonPhoneGap = 14.dp
private val SkeletonHeadHeight = 10.dp
private val SkeletonHeadWidth = 160.dp
private val SkeletonLineHeight = 8.dp
private val SkeletonLines = listOf(220.dp, null, 180.dp, null, null, 200.dp, null, 140.dp, null, null)

private val PhotoWidth = 900.dp
private val PhotoHeight = 760.dp
private val PhotoDeskPad = 32.dp
private val PhotoPhonePad = 16.dp
private val PhotoDeskFooter = 10.dp
private val PhotoPhoneFooter = 12.dp
private val PhotoFooterGap = 8.dp
private val PhotoFooterPadX = 16.dp
private val PhotoGlyph = 20.dp
private val PhotoZoomGap = 10.dp

private val MenuWidth = 320.dp
private val MenuEmptyWidth = 392.dp
private val MenuPad = 4.dp
private val MenuGap = 2.dp
private val MenuGroupPadX = 8.dp
private val MenuGroupTop = 6.dp
private val MenuGroupBottom = 2.dp
private val MenuItemHeight = 40.dp
private val MenuItemPadX = 8.dp
private val MenuItemGap = 10.dp
private val MenuGlyph = 14.dp
private val MenuLines = 1.dp
private val MenuNoteHeight = 32.dp
private val MenuEmptyHeadPadX = 12.dp
private val MenuEmptyHeadTop = 12.dp
private val MenuEmptyHeadBottom = 10.dp
private val MenuEmptyHeadGap = 6.dp
private val MenuEmptyHidden = 12.dp
private val MenuEmptyLinkHeight = 36.dp
private val MenuEmptyLinkPadX = 12.dp
private val MenuEmptyFootPadX = 12.dp
private val MenuEmptyFootTop = 7.dp
private val MenuEmptyFootBottom = 8.dp
private val MenuTextOnlyHeight = 30.dp
private val MenuTextOnlyPad = 11.dp
private val MenuTextOnlyGap = 8.dp
private val SheetRowHeight = 52.dp
private val SheetRowPadX = 20.dp
private val SheetRowGap = 14.dp
private val SheetRowGlyph = 20.dp
private val SheetHiddenGlyph = 14.dp
private val SheetHiddenGap = 8.dp
private val SheetHiddenEmptyBottom = 7.dp
private val SheetHiddenTop = 11.dp
private val SheetHiddenBottom = 4.dp
private val SheetButtonHeight = 46.dp
private val SheetButtonPadX = 16.dp
private val SheetButtonTop = 8.dp
private val SheetLinkGlyph = 16.dp
private val SheetRing = 2.dp
private val PhoneErrorGlyph = 16.dp

// FileViewer

/** Where a file's page is: on its way, there, or not coming. */
enum class FileViewerStatus { Loading, Ready, Error }

/** What went wrong opening a file: the sentence, and its [code] in mono when the server gave one. */
data class FileViewerError(val body: String, val code: String? = null)

/**
 * A file of the chat, opened beside it: a 440 panel on a desktop (the file's icon, name in mono over its [meta], Download, Close, then the
 * page on surface-2); on a [phone] the whole screen, Close first, swipe down to go back. Loading shows the real [step] and the time it's
 * taken over a page-shaped skeleton, and the [note]; an error says what happened with Try again and Download. A ready file draws its
 * [text], or the [content] a screen supplies; with neither it is the can't-preview state. [onDownload] null leaves Download out.
 * Focus goes to Close as it opens; Escape closes.
 */
@Composable
fun FileViewer(
    name: String,
    meta: String,
    status: FileViewerStatus,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    step: String? = null,
    elapsed: String? = null,
    note: String? = null,
    error: FileViewerError? = null,
    text: String? = null,
    phone: Boolean = false,
    onDownload: (() -> Unit)? = null,
    onRetry: (() -> Unit)? = null,
    content: (@Composable () -> Unit)? = null,
) {
    val close = remember { FocusRequester() }
    LaunchedEffect(Unit) { close.requestFocus() }
    val broken = status == FileViewerStatus.Error || (status == FileViewerStatus.Ready && text == null && content == null)
    val shown = error ?: FileViewerError(ERROR_BODY)
    val frame = modifier
        .closesOnEscape(onClose)
        .swipeDownCloses(phone, onClose)
        .semantics { contentDescription = name }
    val body: @Composable ColumnScope.() -> Unit = {
        ViewerHeader(name, meta, phone, close, onDownload, onClose)
        DsRule()
        if (broken) {
            ViewerError(shown, phone, onDownload, onRetry, Modifier.weight(1f))
        } else {
            if (status == FileViewerStatus.Loading) {
                Row(
                    Modifier.fillMaxWidth().height(ViewerStatusHeight).background(Ds.surface).padding(horizontal = ViewerStatusPadX).semantics { liveRegion = LiveRegionMode.Polite },
                    horizontalArrangement = Arrangement.spacedBy(ViewerStatusGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsSpinner(ViewerStatusIcon, Ds.text2)
                    DsText(step.orEmpty(), Ds.label, Ds.text2)
                    if (elapsed != null) DsText("$ELAPSED_PREFIX$elapsed", Ds.label, Ds.text3)
                }
                DsRule()
            }
            val pad = if (phone) ViewerPhonePage else ViewerDeskPage
            Box(Modifier.weight(1f).fillMaxWidth().background(Ds.surface2).padding(pad)) {
                when {
                    content != null -> content()
                    text != null -> Box(
                        Modifier.fillMaxSize().clip(DsShapes.sm).background(Ds.surface).dsOutline(Ds.border).verticalScroll(rememberScrollState()).padding(ViewerPageText),
                    ) { DsText(text, Ds.mono, Ds.text) }
                }
                if (status == FileViewerStatus.Loading) Skeleton(phone, Modifier.matchParentSize())
            }
            if (status == FileViewerStatus.Loading && note != null) {
                DsRule()
                DsText(note, Ds.label, Ds.text3, Modifier.fillMaxWidth().background(Ds.surface).padding(start = ViewerStatusPadX, end = ViewerNoteEnd, top = ViewerNoteY, bottom = ViewerNoteY))
            }
        }
    }
    if (phone) {
        Column(frame.fillMaxSize().background(Ds.bg)) { body() }
    } else {
        Row(frame.width(ViewerWidth).fillMaxHeight().background(Ds.bg)) {
            Box(Modifier.width(Hairline).fillMaxHeight().background(Ds.border))
            Column(Modifier.weight(1f).fillMaxHeight()) { body() }
        }
    }
}

/** A phone screen's swipe down goes back, as the pen's note says. */
@Composable
private fun Modifier.swipeDownCloses(enabled: Boolean, onClose: () -> Unit): Modifier = pointerInput(enabled) {
    if (!enabled) return@pointerInput
    var travelled = 0f
    detectVerticalDragGestures(
        onDragStart = { travelled = 0f },
        onDragEnd = { if (travelled > SWIPE_CLOSE.toPx()) onClose() },
        onDragCancel = { travelled = 0f },
    ) { _, delta -> travelled += delta }
}

@Composable
private fun ViewerHeader(name: String, meta: String, phone: Boolean, close: FocusRequester, onDownload: (() -> Unit)?, onClose: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(if (phone) ViewerPhoneHeader else ViewerDeskHeader)
            .padding(start = if (phone) ViewerPhoneHeadStart else ViewerDeskHeadStart, end = if (phone) ViewerPhoneHeadEnd else ViewerDeskHeadEnd),
        horizontalArrangement = Arrangement.spacedBy(if (phone) ViewerPhoneHeadGap else ViewerDeskHeadGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (phone) {
            FileIconButton(Lucide.X, CLOSE_LABEL, onClose, Modifier.focusRequester(close), shape = DsShapes.full, tint = Ds.text2, fill = Ds.surface2)
        } else {
            DsIcon(Lucide.FileText, ViewerFileIcon, Ds.text2)
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(ViewerLines)) {
            DsText(name, if (phone) monoStyle(Ds.ui) else Ds.mono, Ds.text, singleLine = true)
            DsText(meta, Ds.label, Ds.text3, singleLine = true)
        }
        if (onDownload != null) FileIconButton(Lucide.Download, stringResource(Res.string.ds_download_named, name), onDownload)
        if (!phone) FileIconButton(Lucide.X, CLOSE_LABEL, onClose, Modifier.focusRequester(close))
    }
}

@Composable
private fun ViewerError(error: FileViewerError, phone: Boolean, onDownload: (() -> Unit)?, onRetry: (() -> Unit)?, modifier: Modifier) {
    Column(
        modifier.fillMaxWidth().padding(if (phone) ViewerPhoneErrorPad else ViewerDeskErrorPad),
        verticalArrangement = Arrangement.spacedBy(ViewerErrorGap, Alignment.CenterVertically),
    ) {
        DsIcon(Lucide.Alert, if (phone) ViewerPhoneErrorIcon else ViewerDeskErrorIcon, Ds.danger)
        if (phone) DsText(ERROR_TITLE, Ds.phoneTitle, Ds.text) else DsText(ERROR_TITLE, Ds.title, Ds.text)
        DsText(error.body, if (phone) Ds.body else Ds.caption.copy(lineHeight = Ds.caption.fontSize * LEADING_NORMAL), Ds.text2)
        if (error.code != null) DsText(error.code, Ds.label, Ds.text3)
        if (phone) {
            Column(Modifier.padding(top = ViewerPhoneActionsTop), verticalArrangement = Arrangement.spacedBy(ViewerPhoneButtonGap)) {
                if (onRetry != null) PhoneErrorButton(TRY_AGAIN, Lucide.RotateCcw, true, onRetry)
                if (onDownload != null) PhoneErrorButton(DOWNLOAD, Lucide.Download, false, onDownload)
            }
        } else if (onRetry != null || onDownload != null) {
            Row(Modifier.padding(top = ViewerDeskActionsTop), horizontalArrangement = Arrangement.spacedBy(ViewerActionsGap)) {
                if (onRetry != null) DsButton(TRY_AGAIN, onRetry, variant = DsButtonVariant.Secondary, iconEnd = Lucide.RotateCcw)
                if (onDownload != null) DsButton(DOWNLOAD, onDownload, variant = DsButtonVariant.Ghost, iconStart = Lucide.Download)
            }
        }
    }
}

private const val LEADING_NORMAL = 1.5f

@Composable
private fun PhoneErrorButton(label: String, icon: ai.nomi.designsystem.icon.NomiGlyph, main: Boolean, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    val ink = if (main) Ds.accentInk else Ds.text
    Row(
        Modifier
            .fillMaxWidth()
            .height(targetHeight(ViewerPhoneButton))
            .dsFocusRing(focused, DsShapes.lg, Ds.focus, SheetRing)
            .clip(DsShapes.lg)
            .background(if (main) Ds.accent else Color.Transparent)
            .then(if (main) Modifier else Modifier.border(Hairline, Ds.borderStrong, DsShapes.lg))
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick),
        horizontalArrangement = Arrangement.spacedBy(ViewerActionsGap, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(icon, PhoneErrorGlyph, ink)
        DsText(label, Ds.phone, ink, weight = FontWeight.Medium)
    }
}

/** The page's shape while it opens: a heading and a paragraph of lines on a surface card. */
@Composable
private fun Skeleton(phone: Boolean, modifier: Modifier) {
    Column(
        modifier.clip(DsShapes.sm).background(Ds.surface).dsOutline(Ds.border).padding(if (phone) SkeletonPhonePad else SkeletonDeskPad),
        verticalArrangement = Arrangement.spacedBy(if (phone) SkeletonPhoneGap else SkeletonDeskGap),
    ) {
        Box(Modifier.height(SkeletonHeadHeight).width(SkeletonHeadWidth).clip(DsShapes.xs).background(Ds.surface2))
        Box(Modifier.height(SkeletonHeadHeight).fillMaxWidth().clip(DsShapes.xs).background(Ds.surface2))
        SkeletonLines.forEach { width ->
            Box(Modifier.height(SkeletonLineHeight).then(if (width == null) Modifier.fillMaxWidth() else Modifier.width(width)).clip(DsShapes.xs).background(Ds.surface2))
        }
    }
}

// PhotoViewer

/**
 * A photo of the chat, large: on a desktop a 900 lightbox (the name in mono over its [meta], zoom out, the zoom in mono, zoom in, Download,
 * Close, the photo on surface-2, the footer saying [where] it is with "esc closes"); on a [phone] the whole screen, Close first, and
 * "swipe down closes". Zoom goes 50% to 200% in quarters. [src] has no loader: the photo is drawn as its frame. Focus starts on Close;
 * Escape closes.
 */
@Composable
fun PhotoViewer(
    name: String,
    meta: String,
    src: String,
    where: String,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    phone: Boolean = false,
    onDownload: (() -> Unit)? = null,
) {
    var step by remember { mutableIntStateOf(ZOOM_START) }
    val zoom = ZoomSteps[step]
    val close = remember { FocusRequester() }
    Dialog(onDismissRequest = onClose, properties = DialogProperties(usePlatformDefaultWidth = false, dismissOnClickOutside = false)) {
        LaunchedEffect(Unit) {
            yield()
            close.requestFocus()
        }
        Box(
            Modifier.fillMaxSize().closesOnEscape(onClose).background(if (phone) Ds.bg else Ds.overlay).swipeDownCloses(phone, onClose),
            contentAlignment = Alignment.Center,
        ) {
            val panel = modifier
                .then(
                    if (phone) Modifier.fillMaxSize().background(Ds.bg)
                    else Modifier.widthIn(max = PhotoWidth).fillMaxWidth().heightIn(max = PhotoHeight).fillMaxHeight().dsShadow(DsShapes.md).clip(DsShapes.md).background(Ds.bg).border(Hairline, Ds.borderStrong, DsShapes.md),
                )
                .semantics { contentDescription = name }
            Column(panel) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .height(if (phone) ViewerPhoneHeader else ViewerDeskHeader)
                        .padding(start = if (phone) ViewerPhoneHeadStart else ViewerDeskHeadStart, end = if (phone) ViewerPhoneHeadEnd else ViewerDeskHeadEnd),
                    horizontalArrangement = Arrangement.spacedBy(if (phone) ViewerPhoneHeadGap else ViewerDeskHeadGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (phone) {
                        FileIconButton(Lucide.X, CLOSE_LABEL, onClose, Modifier.focusRequester(close), shape = DsShapes.full, tint = Ds.text2, fill = Ds.surface2)
                    } else {
                        DsIcon(Lucide.Image, ViewerFileIcon, Ds.text2)
                    }
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(ViewerLines)) {
                        DsText(name, if (phone) monoStyle(Ds.ui) else Ds.mono, Ds.text, singleLine = true)
                        DsText(meta, Ds.label, Ds.text3, singleLine = true)
                    }
                    if (!phone) {
                        FileIconButton(Lucide.ZoomOut, ZOOM_OUT_LABEL, { step = (step - 1).coerceAtLeast(0) }, enabled = step > 0)
                        DsText("${(zoom * PERCENT).roundToInt()}%", Ds.label, Ds.text2, Modifier.semantics { liveRegion = LiveRegionMode.Polite })
                        FileIconButton(Lucide.ZoomIn, ZOOM_IN_LABEL, { step = (step + 1).coerceAtMost(ZoomSteps.lastIndex) }, enabled = step < ZoomSteps.lastIndex)
                    }
                    if (onDownload != null) FileIconButton(Lucide.Download, stringResource(Res.string.ds_download_named, name), onDownload)
                    if (!phone) FileIconButton(Lucide.X, CLOSE_LABEL, onClose, Modifier.focusRequester(close))
                }
                DsRule()
                Box(
                    Modifier.weight(1f).fillMaxWidth().clipToBounds().background(Ds.surface2).padding(if (phone) PhotoPhonePad else PhotoDeskPad),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        Modifier
                            .fillMaxSize()
                            .graphicsLayer { scaleX = zoom; scaleY = zoom }
                            .clip(DsShapes.sm)
                            .background(Ds.surface)
                            .dsOutline(Ds.border)
                            .semantics { contentDescription = name; role = Role.Image },
                        contentAlignment = Alignment.Center,
                    ) { DsIcon(Lucide.Image, PhotoGlyph, Ds.text3) }
                }
                DsRule()
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = PhotoFooterPadX, vertical = if (phone) PhotoPhoneFooter else PhotoDeskFooter),
                    horizontalArrangement = Arrangement.spacedBy(PhotoFooterGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsText(where, Ds.label, Ds.text2, Modifier.weight(1f), singleLine = true)
                    DsText(if (phone) SWIPE_CLOSES else ESC_CLOSES, Ds.label, Ds.text3)
                }
            }
        }
    }
}

// VisionModelMenu

/** A model that can read pictures: its [key], the [label] in mono and who pays, [meta] ("Nomi credits · reads images"). */
data class VisionModel(val key: String, val label: String, val meta: String)

/** The models that can see, grouped by who pays. */
data class VisionGroup(val group: String, val models: List<VisionModel>)

/** The focus order of a menu's rows: one requester each, and which has it. */
private class MenuFocus(count: Int) {
    val requesters = List(count) { FocusRequester() }
    var at by mutableIntStateOf(0)
    fun move(to: Int) {
        if (requesters.isEmpty()) return
        at = (to + requesters.size) % requesters.size
        requesters[at].requestFocus()
    }
}

/**
 * The usual model menu, filtered to the models that can see a picture: each by who pays, the model in mono over its [VisionModel.meta],
 * the models left out counted in [hidden] (never silently dropped), and Models & providers ([onOpenSettings]; null leaves it out). With
 * none to offer it says so, offers Add one, and keeps Send text only. With no models at all, and none hidden, there is nothing to say and
 * nothing is drawn. A menu: focus starts on the first model (or Add one); arrows, Home and End move, Escape closes. On a [phone] it is
 * the sheet "Switch model, Models that can see images".
 */
@Composable
fun VisionModelMenu(
    groups: List<VisionGroup>,
    onPick: (String) -> Unit,
    onTextOnly: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    hidden: String? = null,
    onOpenSettings: (() -> Unit)? = null,
    phone: Boolean = false,
) {
    val models = groups.flatMap { it.models }
    val empty = models.isEmpty()
    if (empty && hidden == null) return
    val count = if (empty) (if (onOpenSettings != null) 1 else 0) + 1 else models.size + (if (onOpenSettings != null) 1 else 0)
    val focus = remember(count) { MenuFocus(count) }
    if (!phone) {
        LaunchedEffect(count) {
            yield()
            focus.requesters.firstOrNull()?.requestFocus()
        }
    }
    if (phone) {
        VisionSheet(groups, empty, hidden, onOpenSettings, focus, onPick, onTextOnly, onClose)
    } else if (empty) {
        EmptyMenu(modifier, hidden, onOpenSettings, focus, onTextOnly, onClose)
    } else {
        ModelMenu(modifier, groups, hidden, onOpenSettings, focus, onPick, onClose)
    }
}

private fun Modifier.menuKeys(focus: MenuFocus, onClose: () -> Unit): Modifier = onPreviewKeyEvent { event ->
    if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
    when (event.key) {
        Key.DirectionDown -> { focus.move(focus.at + 1); true }
        Key.DirectionUp -> { focus.move(focus.at - 1); true }
        Key.MoveHome -> { focus.move(0); true }
        Key.MoveEnd -> { focus.move(focus.requesters.lastIndex); true }
        Key.Escape -> { onClose(); true }
        Key.Tab -> { onClose(); false }
        else -> false
    }
}

@Composable
private fun Modifier.menuBox(width: Dp): Modifier = this
    .widthIn(max = width)
    .fillMaxWidth()
    .dsShadow(DsShapes.md)
    .clip(DsShapes.md)
    .background(Ds.surface)
    .border(Hairline, Ds.borderStrong, DsShapes.md)

/** One row of the menu: takes focus in order, lit while focused or under the pointer. */
@Composable
private fun MenuRow(
    index: Int,
    focus: MenuFocus,
    height: Dp,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    padX: Dp = MenuItemPadX,
    shape: androidx.compose.ui.graphics.Shape = DsShapes.xs,
    content: @Composable RowScope.(lit: Boolean) -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }
    Row(
        modifier
            .fillMaxWidth()
            .height(targetHeight(height))
            .clip(shape)
            .background(if (hovered || focused) Ds.surface2 else Color.Transparent)
            .focusRequester(focus.requesters[index])
            .onFocusChanged { focused = it.isFocused; if (it.isFocused) focus.at = index }
            .hoverable(interaction)
            .clickable(interaction, indication = null, role = Role.Button, onClick = onClick)
            .padding(horizontal = padX),
        horizontalArrangement = Arrangement.spacedBy(MenuItemGap),
        verticalAlignment = Alignment.CenterVertically,
    ) { content(hovered || focused) }
}

@Composable
private fun ModelMenu(modifier: Modifier, groups: List<VisionGroup>, hidden: String?, onOpenSettings: (() -> Unit)?, focus: MenuFocus, onPick: (String) -> Unit, onClose: () -> Unit) {
    var index = 0
    Column(
        modifier.menuBox(MenuWidth).menuKeys(focus, onClose).padding(MenuPad).describedAs(Res.string.ds_switch_model),
        verticalArrangement = Arrangement.spacedBy(MenuGap),
    ) {
        groups.forEach { group ->
            DsText(group.group.uppercase(), Ds.labelCaps, Ds.text3, Modifier.padding(start = MenuGroupPadX, end = MenuGroupPadX, top = MenuGroupTop, bottom = MenuGroupBottom))
            group.models.forEach { model ->
                MenuRow(index++, focus, MenuItemHeight, { onPick(model.key) }) { lit ->
                    DsIcon(Lucide.Cpu, MenuGlyph, Ds.text2)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(MenuLines)) {
                        DsText(model.label, Ds.mono, Ds.text, singleLine = true)
                        DsText(model.meta, Ds.label, Ds.text3, singleLine = true)
                    }
                    if (lit) DsIcon(Lucide.CornerDownLeft, MenuGlyph, Ds.text2)
                }
            }
        }
        if (hidden != null || onOpenSettings != null) DsRule()
        if (hidden != null) {
            Row(Modifier.fillMaxWidth().height(MenuNoteHeight).padding(horizontal = MenuItemPadX), horizontalArrangement = Arrangement.spacedBy(MenuItemGap), verticalAlignment = Alignment.CenterVertically) {
                DsIcon(Lucide.EyeOff, MenuGlyph, Ds.text3)
                DsText(hidden, Ds.label, Ds.text3, singleLine = true)
            }
        }
        if (onOpenSettings != null) {
            MenuRow(index++, focus, MenuNoteHeight, onOpenSettings) {
                DsIcon(Lucide.Sliders, MenuGlyph, Ds.text3)
                DsText(MODELS_PROVIDERS, Ds.ui, Ds.text2)
            }
        }
    }
}

@Composable
private fun EmptyMenu(modifier: Modifier, hidden: String?, onOpenSettings: (() -> Unit)?, focus: MenuFocus, onTextOnly: () -> Unit, onClose: () -> Unit) {
    var index = 0
    Column(modifier.menuBox(MenuEmptyWidth).menuKeys(focus, onClose).describedAs(Res.string.ds_no_vision)) {
        Column(
            Modifier.fillMaxWidth().padding(start = MenuEmptyHeadPadX, end = MenuEmptyHeadPadX, top = MenuEmptyHeadTop, bottom = MenuEmptyHeadBottom),
            verticalArrangement = Arrangement.spacedBy(MenuEmptyHeadGap),
        ) {
            DsText(NONE_TITLE, Ds.title, Ds.text)
            if (hidden != null) {
                Row(horizontalArrangement = Arrangement.spacedBy(MenuTextOnlyGap), verticalAlignment = Alignment.CenterVertically) {
                    DsIcon(Lucide.EyeOff, MenuEmptyHidden, Ds.text3)
                    DsText(hidden, Ds.label, Ds.text3)
                }
            }
        }
        if (onOpenSettings != null) {
            DsRule()
            MenuRow(index++, focus, MenuEmptyLinkHeight, onOpenSettings, padX = MenuEmptyLinkPadX, shape = androidx.compose.ui.graphics.RectangleShape) {
                DsIcon(Lucide.Sliders, MenuGlyph, Ds.text2)
                DsText(NONE_ADD, Ds.ui, Ds.text, Modifier.weight(1f))
                DsIcon(Lucide.ArrowUpRight, MenuGlyph, Ds.text2)
            }
        }
        DsRule()
        Row(Modifier.fillMaxWidth().padding(start = MenuEmptyFootPadX, end = MenuEmptyFootPadX, top = MenuEmptyFootTop, bottom = MenuEmptyFootBottom)) {
            val interaction = remember { MutableInteractionSource() }
            val hovered by interaction.collectIsHoveredAsState()
            var focused by remember { mutableStateOf(false) }
            Row(
                Modifier
                    .height(targetHeight(MenuTextOnlyHeight))
                    .clip(DsShapes.sm)
                    .background(if (hovered || focused) Ds.surface2 else Color.Transparent)
                    .border(Hairline, Ds.borderStrong, DsShapes.sm)
                    .focusRequester(focus.requesters[index])
                    .onFocusChanged { focused = it.isFocused; if (it.isFocused) focus.at = index }
                    .hoverable(interaction)
                    .clickable(interaction, indication = null, role = Role.Button, onClick = onTextOnly)
                    .padding(horizontal = MenuTextOnlyPad),
                horizontalArrangement = Arrangement.spacedBy(MenuTextOnlyGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsText(SEND_TEXT_ONLY, Ds.ui, Ds.text)
                DsIcon(Lucide.Send, MenuGlyph, Ds.text2)
            }
        }
    }
}

@Composable
private fun VisionSheet(
    groups: List<VisionGroup>,
    empty: Boolean,
    hidden: String?,
    onOpenSettings: (() -> Unit)?,
    focus: MenuFocus,
    onPick: (String) -> Unit,
    onTextOnly: () -> Unit,
    onClose: () -> Unit,
) {
    DsBottomSheet(true, onClose, if (empty) NONE_TITLE else SWITCH_MODEL, subtitle = if (empty) SWITCH_MODEL else SHEET_SUBTITLE) {
        // The sheet's own dialog takes focus as it opens; the first model (or Add one) takes it after, as on a desktop.
        LaunchedEffect(Unit) {
            yield()
            focus.requesters.firstOrNull()?.requestFocus()
        }
        var index = 0
        if (empty) {
            if (hidden != null) {
                Row(
                    Modifier.fillMaxWidth().padding(start = SheetRowPadX, end = SheetRowPadX, bottom = SheetHiddenEmptyBottom),
                    horizontalArrangement = Arrangement.spacedBy(SheetHiddenGap),
                ) {
                    DsIcon(Lucide.EyeOff, SheetHiddenGlyph, Ds.text3)
                    DsText(hidden, Ds.label, Ds.text3)
                }
                DsRule()
            }
            if (onOpenSettings != null) {
                SheetRow(index++, focus, onOpenSettings) {
                    DsIcon(Lucide.Sliders, SheetRowGlyph, Ds.text2)
                    DsText(NONE_ADD, Ds.phone, Ds.text, Modifier.weight(1f), singleLine = true)
                    DsIcon(Lucide.ArrowUpRight, SheetLinkGlyph, Ds.text3)
                }
            }
            SheetTextOnly(focus.requesters[index], onTextOnly)
        } else {
            groups.forEach { group ->
                group.models.forEach { model ->
                    SheetRow(index++, focus, { onPick(model.key) }) {
                        DsIcon(Lucide.Cpu, SheetRowGlyph, Ds.text2)
                        DsText(model.label, monoStyle(Ds.body), Ds.text, Modifier.weight(1f), singleLine = true)
                        DsText(model.meta, Ds.label, Ds.text3)
                    }
                }
            }
            if (hidden != null) {
                DsRule()
                Row(
                    Modifier.fillMaxWidth().padding(start = SheetRowPadX, end = SheetRowPadX, top = SheetHiddenTop, bottom = SheetHiddenBottom),
                    horizontalArrangement = Arrangement.spacedBy(SheetHiddenGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.EyeOff, SheetHiddenGlyph, Ds.text3)
                    DsText(hidden, Ds.label, Ds.text3)
                }
            }
            if (onOpenSettings != null) {
                SheetRow(index++, focus, onOpenSettings) {
                    DsIcon(Lucide.Sliders, SheetRowGlyph, Ds.text2)
                    DsText(MODELS_PROVIDERS, Ds.phone, Ds.text, Modifier.weight(1f), singleLine = true)
                    DsIcon(Lucide.ArrowUpRight, SheetLinkGlyph, Ds.text3)
                }
            }
        }
    }
}

@Composable
private fun SheetRow(index: Int, focus: MenuFocus, onClick: () -> Unit, content: @Composable RowScope.() -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .fillMaxWidth()
            .height(targetHeight(SheetRowHeight))
            .dsFocusRing(focused, DsShapes.xs, Ds.focus, SheetRing, -SheetRing)
            .focusRequester(focus.requesters[index])
            .onFocusChanged { focused = it.isFocused; if (it.isFocused) focus.at = index }
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = SheetRowPadX),
        horizontalArrangement = Arrangement.spacedBy(SheetRowGap),
        verticalAlignment = Alignment.CenterVertically,
        content = content,
    )
}

/** The sheet's Send text only: a full-width outlined 46 button, no icon. */
@Composable
private fun SheetTextOnly(requester: FocusRequester, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Box(Modifier.fillMaxWidth().padding(start = SheetButtonPadX, end = SheetButtonPadX, top = SheetButtonTop)) {
        Box(
            Modifier
                .fillMaxWidth()
                .height(targetHeight(SheetButtonHeight))
                .dsFocusRing(focused, DsShapes.lg, Ds.focus, SheetRing)
                .clip(DsShapes.lg)
                .border(Hairline, Ds.borderStrong, DsShapes.lg)
                .focusRequester(requester)
                .onFocusChanged { focused = it.isFocused }
                .clickable(role = Role.Button, onClick = onClick),
            contentAlignment = Alignment.Center,
        ) { DsText(SEND_TEXT_ONLY, Ds.phone, Ds.text, weight = FontWeight.Medium) }
    }
}

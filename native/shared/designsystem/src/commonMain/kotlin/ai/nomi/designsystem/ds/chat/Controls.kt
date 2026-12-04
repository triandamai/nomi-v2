package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsCard
import ai.nomi.designsystem.ds.RELAXED_LINE_HEIGHT
import ai.nomi.designsystem.ds.DsChevron
import ai.nomi.designsystem.ds.dsShadow
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.ds.DsCardTitle
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.footerNote
import ai.nomi.designsystem.ds.DsBareField
import ai.nomi.designsystem.ds.DsBareIcon
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsDialog
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsMenu
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.DsSearch
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.DsTextAction
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.MascotStack
import ai.nomi.designsystem.ds.MenuEntry
import ai.nomi.designsystem.ds.MinTouch
import ai.nomi.designsystem.ds.blinkAlpha
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isMetaPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ai.nomi.designsystem.i18n.describedAs
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_as_list
import ai.nomi.designsystem.resources.ds_ask_instead
import ai.nomi.designsystem.resources.ds_attach_footer
import ai.nomi.designsystem.resources.ds_can_leave
import ai.nomi.designsystem.resources.ds_cancel
import ai.nomi.designsystem.resources.ds_cancel_upload
import ai.nomi.designsystem.resources.ds_chat_name
import ai.nomi.designsystem.resources.ds_collapsed
import ai.nomi.designsystem.resources.ds_connect
import ai.nomi.designsystem.resources.ds_connect_disconnect
import ai.nomi.designsystem.resources.ds_connect_safe
import ai.nomi.designsystem.resources.ds_connect_service
import ai.nomi.designsystem.resources.ds_continue
import ai.nomi.designsystem.resources.ds_copied
import ai.nomi.designsystem.resources.ds_crew_working
import ai.nomi.designsystem.resources.ds_delete_chat
import ai.nomi.designsystem.resources.ds_discard
import ai.nomi.designsystem.resources.ds_discard_recording
import ai.nomi.designsystem.resources.ds_draft_kept
import ai.nomi.designsystem.resources.ds_edit
import ai.nomi.designsystem.resources.ds_expanded
import ai.nomi.designsystem.resources.ds_export
import ai.nomi.designsystem.resources.ds_from_drive
import ai.nomi.designsystem.resources.ds_from_memory
import ai.nomi.designsystem.resources.ds_from_memory_more
import ai.nomi.designsystem.resources.ds_handed
import ai.nomi.designsystem.resources.ds_jump_latest
import ai.nomi.designsystem.resources.ds_loading_older
import ai.nomi.designsystem.resources.ds_manage
import ai.nomi.designsystem.resources.ds_members_see
import ai.nomi.designsystem.resources.ds_more_detail
import ai.nomi.designsystem.resources.ds_move_chat
import ai.nomi.designsystem.resources.ds_move_chat_title
import ai.nomi.designsystem.resources.ds_move_to_project
import ai.nomi.designsystem.resources.ds_new_replies
import ai.nomi.designsystem.resources.ds_new_version
import ai.nomi.designsystem.resources.ds_new_version_of
import ai.nomi.designsystem.resources.ds_new_while_away
import ai.nomi.designsystem.resources.ds_no_projects_match
import ai.nomi.designsystem.resources.ds_not_now
import ai.nomi.designsystem.resources.ds_nothing_undone
import ai.nomi.designsystem.resources.ds_other_model
import ai.nomi.designsystem.resources.ds_paste_link
import ai.nomi.designsystem.resources.ds_photo
import ai.nomi.designsystem.resources.ds_pin_sidebar
import ai.nomi.designsystem.resources.ds_recording
import ai.nomi.designsystem.resources.ds_remove_named
import ai.nomi.designsystem.resources.ds_rename_chat
import ai.nomi.designsystem.resources.ds_rename_keys
import ai.nomi.designsystem.resources.ds_resume
import ai.nomi.designsystem.resources.ds_save_send
import ai.nomi.designsystem.resources.ds_saved_memory
import ai.nomi.designsystem.resources.ds_search_projects
import ai.nomi.designsystem.resources.ds_send_as_file
import ai.nomi.designsystem.resources.ds_share_chat
import ai.nomi.designsystem.resources.ds_shorter
import ai.nomi.designsystem.resources.ds_sign_in_again
import ai.nomi.designsystem.resources.ds_signed_out
import ai.nomi.designsystem.resources.ds_signed_out_body
import ai.nomi.designsystem.resources.ds_start_over
import ai.nomi.designsystem.resources.ds_stop_all
import ai.nomi.designsystem.resources.ds_stop_reply
import ai.nomi.designsystem.resources.ds_stopped_by_you
import ai.nomi.designsystem.resources.ds_supervisor_stopped
import ai.nomi.designsystem.resources.ds_too_long
import ai.nomi.designsystem.resources.ds_transcribed
import ai.nomi.designsystem.resources.ds_try_again
import ai.nomi.designsystem.resources.ds_undo
import ai.nomi.designsystem.resources.ds_unpin_sidebar
import ai.nomi.designsystem.resources.ds_upload_file
import ai.nomi.designsystem.resources.ds_upload_progress_of
import ai.nomi.designsystem.resources.ds_use_recording
import ai.nomi.designsystem.resources.ds_writing
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

/** One bar of the voice recorder's level meter. */
const val DS_LEVEL_BAR_TAG = "ds-level-bar"

private const val LEVEL_MIN_DP = 4
private const val LEVEL_RANGE_DP = 24
private const val PERCENT = 100
private val SESSION_WIDTH = 420.dp
private val JUMP_HEIGHT = 30.dp
private val JUMP_PAD = 11.dp
private val MEMORY_LIST_INDENT = 18.dp
private val MEMORY_LIST_GAP = 4.dp

enum class AttachSource { File, Photo, Drive, Link }

/** What you can attach: a file, a photo, Drive (when someone reaches it for you), a link; and the limits. */
@Composable
fun AttachMenu(max: String, onPick: (AttachSource) -> Unit, modifier: Modifier = Modifier, driveBy: String? = null, inline: Boolean = false, trigger: @Composable (open: () -> Unit, expanded: Boolean) -> Unit = { _, _ -> }) {
    DsMenu(
        listOfNotNull(
            MenuEntry.Item(stringResource(Res.string.ds_upload_file), Lucide.Paperclip, onSelect = { onPick(AttachSource.File) }),
            MenuEntry.Item(stringResource(Res.string.ds_photo), Lucide.Image, onSelect = { onPick(AttachSource.Photo) }),
            driveBy?.let { MenuEntry.Item(stringResource(Res.string.ds_from_drive), Lucide.HardDrive, meta = it, onSelect = { onPick(AttachSource.Drive) }) },
            MenuEntry.Item(stringResource(Res.string.ds_paste_link), Lucide.Link, onSelect = { onPick(AttachSource.Link) }),
        ),
        modifier, footer = stringResource(Res.string.ds_attach_footer, max), wide = true, inline = inline, trigger = trigger,
    )
}

/** A file going with the message: its name and detail; while uploading a thin bar fills as it goes. */
@Composable
fun AttachmentChip(name: String, detail: String, modifier: Modifier = Modifier, progress: Float? = null, onRemove: (() -> Unit)? = null) {
    val uploading = progress != null
    val fill by animateFloatAsState((progress ?: 0f).coerceIn(0f, 1f), DsMotion.spatial(), label = "upload-fill")
    Row(
        modifier.then(if (uploading) Modifier.width(250.dp) else Modifier.widthIn(max = 320.dp)).clip(DsShapes.sm).background(Ds.surface).dsOutline(Ds.borderStrong)
            .padding(start = 10.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.FileText, 20.dp, Ds.text2)
        Column(Modifier.weight(1f, fill = uploading), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            DsText(name, Ds.mono, Ds.text, singleLine = true)
            if (uploading) {
                Box(Modifier.padding(vertical = 2.dp).fillMaxWidth().height(3.dp).clip(DsShapes.xs).background(Ds.surface2).describedAs(Res.string.ds_upload_progress_of, name, "${(fill * PERCENT).toInt()}%")) {
                    Box(Modifier.fillMaxWidth(fill).fillMaxHeight().clip(DsShapes.xs).background(Ds.accent))
                }
            }
            DsText(detail, Ds.label, Ds.text3, singleLine = true)
        }
        if (onRemove != null) DsBareIcon(Lucide.X, if (uploading) stringResource(Res.string.ds_cancel_upload, name) else stringResource(Res.string.ds_remove_named, name), onRemove, tint = Ds.text2)
    }
}

/** A picture going with the message, as a thumbnail, with a remove badge. */
@Composable
fun AttachmentImage(description: String, modifier: Modifier = Modifier, onRemove: (() -> Unit)? = null, image: @Composable () -> Unit) {
    Box(modifier.size(44.dp)) {
        Box(Modifier.size(44.dp).clip(DsShapes.sm).background(Ds.surface2).dsOutline(Ds.borderStrong).semantics { contentDescription = description }) { image() }
        if (onRemove != null) {
            Box(
                Modifier.align(Alignment.TopEnd).offset(6.dp, (-6).dp).size(20.dp).clip(DsShapes.full).background(Ds.surface).border(Hairline, Ds.borderStrong, DsShapes.full)
                    .clickable(role = Role.Button, onClick = onRemove).describedAs(Res.string.ds_remove_named, description),
                contentAlignment = Alignment.Center,
            ) { DsIcon(Lucide.X, 12.dp, Ds.text2) }
        }
    }
}

/** The message is too long for one: how long against the limit, and sending it as a file instead. */
@Composable
fun ComposerLimit(count: String, max: String, modifier: Modifier = Modifier, onFile: (() -> Unit)? = null) {
    FlowRow(
        modifier.fillMaxWidth().semantics { liveRegion = LiveRegionMode.Assertive },
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            DsIcon(Lucide.Alert, 12.dp, Ds.danger)
            Text("$count / $max", style = Ds.label, color = Ds.danger)
        }
        Text(stringResource(Res.string.ds_too_long), style = Ds.caption, color = Ds.text2, modifier = Modifier.weight(1f))
        if (onFile != null) DsTextAction(stringResource(Res.string.ds_send_as_file), onFile, color = Ds.text)
    }
}

/** "Copied", in a small inverse chip that pops in. */
@Composable
fun CopiedNote(modifier: Modifier = Modifier, label: String = stringResource(Res.string.ds_copied)) {
    Row(
        modifier.clip(DsShapes.sm).background(Ds.text).padding(horizontal = 8.dp, vertical = 4.dp).semantics { liveRegion = LiveRegionMode.Polite },
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.Check, 12.dp, Ds.bg)
        Text(label, style = Ds.caption, color = Ds.bg)
    }
}

/**
 * Editing a sent message in place: the field takes focus at the end, Esc cancels, ⌘↵ saves. It sends as a new
 * version; the old reply stays in [version].
 */
@Composable
fun MessageEditor(value: String, onSave: (String) -> Unit, onCancel: () -> Unit, modifier: Modifier = Modifier, version: String? = null) {
    var text by remember { mutableStateOf(value) }
    val changed = text.isNotBlank() && text.trim() != value.trim()
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
        Column(
            Modifier.widthIn(max = 576.dp).fillMaxWidth().clip(DsShapes.md).background(Ds.surface2).border(Hairline, Ds.accent, DsShapes.md).padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            DsBareField(
                text, { text = it }, "", Ds.body,
                Modifier.fillMaxWidth().focusRequester(focus).onPreviewKeyEvent { event ->
                    when {
                        event.type != KeyEventType.KeyDown -> false
                        event.key == Key.Escape -> { onCancel(); true }
                        event.key == Key.Enter && (event.isMetaPressed || event.isCtrlPressed) && changed -> { onSave(text.trim()); true }
                        else -> false
                    }
                },
                singleLine = false,
            )
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                Text(
                    if (version != null) stringResource(Res.string.ds_new_version_of, version) else stringResource(Res.string.ds_new_version),
                    style = Ds.label, color = Ds.text3, modifier = Modifier.footerNote(this),
                )
                DsButton(stringResource(Res.string.ds_cancel), onCancel, variant = DsButtonVariant.Ghost)
                DsButton(stringResource(Res.string.ds_save_send), { onSave(text.trim()) }, iconEnd = Lucide.ArrowUp, enabled = changed)
            }
        }
    }
}

sealed interface RegenerateChoice {
    enum class Style { Again, Shorter, Longer, List }
    data class WithStyle(val style: Style) : RegenerateChoice
    data class WithModel(val model: String) : RegenerateChoice
}

data class RegenerateModel(val name: String, val source: String, val icon: NomiGlyph? = null)

/** How to try again: the same, shorter, longer, as a list, or with another model. */
@Composable
fun RegenerateMenu(onPick: (RegenerateChoice) -> Unit, modifier: Modifier = Modifier, models: List<RegenerateModel> = emptyList(), inline: Boolean = false, trigger: @Composable (open: () -> Unit, expanded: Boolean) -> Unit = { _, _ -> }) {
    val styles = listOf(
        MenuEntry.Item(stringResource(Res.string.ds_try_again), Lucide.Refresh, shortcut = "⌘R", onSelect = { onPick(RegenerateChoice.WithStyle(RegenerateChoice.Style.Again)) }),
        MenuEntry.Item(stringResource(Res.string.ds_shorter), Lucide.Minimize, onSelect = { onPick(RegenerateChoice.WithStyle(RegenerateChoice.Style.Shorter)) }),
        MenuEntry.Item(stringResource(Res.string.ds_more_detail), Lucide.Maximize, onSelect = { onPick(RegenerateChoice.WithStyle(RegenerateChoice.Style.Longer)) }),
        MenuEntry.Item(stringResource(Res.string.ds_as_list), Lucide.List, onSelect = { onPick(RegenerateChoice.WithStyle(RegenerateChoice.Style.List)) }),
    )
    val others = if (models.isEmpty()) emptyList() else listOf(MenuEntry.Divider, MenuEntry.Group(stringResource(Res.string.ds_other_model))) +
        models.map { MenuEntry.Item(it.name, it.icon, meta = it.source, onSelect = { onPick(RegenerateChoice.WithModel(it.name)) }) }
    DsMenu(styles + others, modifier, wide = true, inline = inline, trigger = trigger)
}

/** Stops the reply being written, with its key (esc). */
@Composable
fun StopHint(onStop: () -> Unit, modifier: Modifier = Modifier) {
    Row(
        modifier.heightIn(min = 32.dp).clip(DsShapes.full).border(Hairline, Ds.borderStrong, DsShapes.full).clickable(role = Role.Button, onClick = onStop).padding(horizontal = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(stringResource(Res.string.ds_stop_reply), style = Ds.caption, color = Ds.text)
        Text("esc", style = Ds.label, color = Ds.text3)
    }
}

/**
 * Recording a voice note: discard, a live red dot, the time, the input level as bars (the newest still settling,
 * dimmer), the language, and done. Each bar grows to its level.
 */
@Composable
fun VoiceRecorder(elapsed: String, levels: List<Float>, language: String, onCancel: () -> Unit, onDone: () -> Unit, modifier: Modifier = Modifier, fading: Int = 0) {
    Row(
        modifier.fillMaxWidth().heightIn(min = 56.dp).clip(DsShapes.md).background(Ds.surface).dsOutline(Ds.borderStrong, DsShapes.md).padding(horizontal = 6.dp)
            .describedAs(Res.string.ds_recording),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIconButton(Lucide.X, stringResource(Res.string.ds_discard_recording), onCancel, variant = DsIconButtonVariant.Ghost)
        Box(Modifier.size(8.dp).alpha(blinkAlpha()).clip(DsShapes.full).background(Ds.danger))
        Text(elapsed, style = Ds.label, color = Ds.text)
        Row(Modifier.weight(1f).height(28.dp), horizontalArrangement = Arrangement.spacedBy(2.dp), verticalAlignment = Alignment.CenterVertically) {
            levels.forEachIndexed { index, level ->
                val height by animateDpAsState((LEVEL_MIN_DP + level.coerceIn(0f, 1f) * LEVEL_RANGE_DP).dp, DsMotion.spatial(), label = "level")
                Box(Modifier.testTag(DS_LEVEL_BAR_TAG).width(3.dp).height(height).clip(DsShapes.full).background(if (index >= levels.size - fading) Ds.borderStrong else Ds.text2))
            }
        }
        Text(language, style = Ds.label, color = Ds.text3)
        DsIconButton(Lucide.Check, stringResource(Res.string.ds_use_recording), onDone, variant = DsIconButtonVariant.Send)
    }
}

/** Under a transcribed message: how long the audio was, and that it can be edited. */
@Composable
fun VoiceTranscribed(duration: String, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        DsIcon(Lucide.Mic, 12.dp, Ds.text3, Modifier.padding(top = 1.dp))
        Text(stringResource(Res.string.ds_transcribed, duration), style = Ds.label, color = Ds.text3)
    }
}

enum class BannerKind { Offline, Online, Slow, Expiring, Quota }

/** A state the whole chat is in (offline, back online, slow, key expiring, quota), with what to do about it. */
@Composable
fun Banner(kind: BannerKind, text: String, modifier: Modifier = Modifier, actionLabel: String? = null, onAction: (() -> Unit)? = null) {
    val bg by animateColorAsState(
        when (kind) {
            BannerKind.Offline -> Ds.warningBg
            BannerKind.Online -> Ds.accentBg
            else -> Ds.surface
        },
        DsMotion.effects(), label = "banner-bg",
    )
    val icon = when (kind) {
        BannerKind.Offline -> Lucide.WifiOff
        BannerKind.Online -> Lucide.Wifi
        BannerKind.Slow -> Lucide.Activity
        BannerKind.Expiring -> Lucide.KeyRound
        BannerKind.Quota -> Lucide.Gauge
    }
    val tint = when (kind) {
        BannerKind.Online -> Ds.accent
        BannerKind.Quota -> Ds.text2
        else -> Ds.warning
    }
    NoteRow(modifier.semantics { liveRegion = LiveRegionMode.Polite }, bg, outline = kind != BannerKind.Offline && kind != BannerKind.Online) {
        AnimatedContent(icon, label = "banner-icon") { DsIcon(it, 14.dp, tint) }
        Text(text, style = Ds.caption, color = Ds.text, modifier = Modifier.weight(1f))
        if (actionLabel != null && onAction != null) DsTextAction(actionLabel, onAction)
    }
}

enum class ReplyStatus { Done, Streaming, Stopped, Interrupted }

/**
 * A reply's prose: while it streams a caret blinks at the end; stopped says when, with continue; interrupted names
 * why it was cut off, with start over and continue.
 */
@Composable
fun ReplyText(
    text: String,
    modifier: Modifier = Modifier,
    status: ReplyStatus = ReplyStatus.Done,
    elapsed: String = "",
    reason: String = "",
    onContinue: (() -> Unit)? = null,
    onRestart: (() -> Unit)? = null,
) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(if (status == ReplyStatus.Interrupted) 10.dp else 8.dp)) {
        Row(verticalAlignment = Alignment.Bottom) {
            DsText(text, Ds.body.copy(lineHeight = RELAXED_LINE_HEIGHT), Ds.text2, Modifier.weight(1f, fill = false))
            if (status == ReplyStatus.Streaming) {
                Box(Modifier.padding(start = 2.dp, bottom = 4.dp).width(8.dp).height(16.dp).alpha(blinkAlpha()).background(Ds.accent).describedAs(Res.string.ds_writing))
            }
        }
        AnimatedVisibility(status == ReplyStatus.Stopped, enter = fadeIn(DsMotion.effects()), exit = fadeOut(DsMotion.fast())) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                DsIcon(Lucide.Square, 12.dp, Ds.text3)
                Text(stringResource(Res.string.ds_stopped_by_you, elapsed), style = Ds.label, color = Ds.text3)
                if (onContinue != null) DsTextAction(stringResource(Res.string.ds_continue), onContinue)
            }
        }
        AnimatedVisibility(status == ReplyStatus.Interrupted, enter = fadeIn(DsMotion.effects()) + slideInVertically(DsMotion.spatial()) { -it / 2 }, exit = fadeOut(DsMotion.fast()) + slideOutVertically(DsMotion.fast()) { -it / 2 }) {
            FlowRow(
                Modifier.fillMaxWidth().clip(DsShapes.sm).background(Ds.warningBg).padding(start = 12.dp, end = 8.dp, top = 8.dp, bottom = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                itemVerticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Unplug, 14.dp, Ds.warning)
                Text(reason, style = Ds.caption, color = Ds.text, modifier = Modifier.weight(1f).widthIn(min = 160.dp))
                if (onRestart != null) DsButton(stringResource(Res.string.ds_start_over), onRestart, variant = DsButtonVariant.Ghost, iconStart = Lucide.RotateCcw)
                if (onContinue != null) DsButton(stringResource(Res.string.ds_continue), onContinue, variant = DsButtonVariant.Secondary, iconEnd = Lucide.ArrowRight)
            }
        }
    }
}

enum class ChatAction { Rename, Pin, Move, Export, Share, Delete }

/** A chat's options: rename, pin, move to a project, export, share, delete. */
@Composable
fun ChatMenu(onPick: (ChatAction) -> Unit, modifier: Modifier = Modifier, pinned: Boolean = false, inline: Boolean = false, trigger: @Composable (open: () -> Unit, expanded: Boolean) -> Unit = { _, _ -> }) {
    DsMenu(
        listOf(
            MenuEntry.Item(stringResource(Res.string.ds_rename_chat), Lucide.Pencil, shortcut = "F2", onSelect = { onPick(ChatAction.Rename) }),
            MenuEntry.Item(stringResource(if (pinned) Res.string.ds_unpin_sidebar else Res.string.ds_pin_sidebar), if (pinned) Lucide.PinOff else Lucide.Pin, onSelect = { onPick(ChatAction.Pin) }),
            MenuEntry.Item(stringResource(Res.string.ds_move_to_project), Lucide.FolderInput, onSelect = { onPick(ChatAction.Move) }),
            MenuEntry.Item(stringResource(Res.string.ds_export), Lucide.Download, meta = "md · pdf", onSelect = { onPick(ChatAction.Export) }),
            MenuEntry.Item(stringResource(Res.string.ds_share_chat), Lucide.Share, onSelect = { onPick(ChatAction.Share) }),
            MenuEntry.Divider,
            MenuEntry.Item(stringResource(Res.string.ds_delete_chat), Lucide.Trash, danger = true, onSelect = { onPick(ChatAction.Delete) }),
        ),
        modifier, wide = true, inline = inline, trigger = trigger,
    )
}

/** A day in the thread: a rule, the date in mono capitals, a rule. */
@Composable
fun DateDivider(label: String, modifier: Modifier = Modifier) = Divider(label, label.uppercase(), Ds.border, Ds.text3, modifier)

/** Where the replies you missed start, in the accent. */
@Composable
fun NewDivider(count: Int, modifier: Modifier = Modifier) =
    pluralStringResource(Res.plurals.ds_new_while_away, count, count).let { Divider(it, it, Ds.accent, Ds.accent, modifier) }

/** A rule, a label, a rule: it is named [name] (the label as written), and drawn as [label] (capitals, as the web's CSS does). */
@Composable
private fun Divider(name: String, label: String, line: Color, ink: Color, modifier: Modifier) {
    Row(modifier.fillMaxWidth().semantics(mergeDescendants = true) { contentDescription = name }, horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f).height(Hairline).background(line))
        Text(label, style = Ds.labelCaps, color = ink)
        Box(Modifier.weight(1f).height(Hairline).background(line))
    }
}

/** Back to the bottom of the thread, saying how many replies came in meanwhile. Slides up when it appears. */
@Composable
fun JumpToLatest(count: Int, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    Row(
        modifier.dsShadow(DsShapes.full).height(targetHeight(JUMP_HEIGHT)).clip(DsShapes.full).background(if (hovered) Ds.border else Ds.surface2).border(Hairline, Ds.borderStrong, DsShapes.full)
            .hoverable(interaction).clickable(interaction, indication = null, role = Role.Button, onClick = onClick).padding(horizontal = JUMP_PAD),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.ArrowDown, 14.dp, Ds.text)
        AnimatedContent(count, label = "jump-count") {
            Text(
                if (it == 0) stringResource(Res.string.ds_jump_latest) else pluralStringResource(Res.plurals.ds_new_replies, it, it),
                style = Ds.caption.copy(fontWeight = FontWeight.Medium), color = Ds.text,
            )
        }
    }
}

/** Older messages on their way in, at the top of the thread. */
@Composable
fun LoadingOlder(modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().padding(vertical = 8.dp).semantics { liveRegion = LiveRegionMode.Polite }, horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally), verticalAlignment = Alignment.CenterVertically) {
        DsSpinner(12.dp, Ds.text3)
        Text(stringResource(Res.string.ds_loading_older), style = Ds.label, color = Ds.text3)
    }
}

data class MoveProject(val id: String, val name: String, val workspace: String, val shared: String? = null)

/** Moving a chat into a project: search them, pick one (a check slides in), and what sharing it means. */
@Composable
fun MoveDialog(open: Boolean, projects: List<MoveProject>, onMove: (String) -> Unit, onDismiss: () -> Unit, inline: Boolean = false, initialChosen: String? = null) {
    var query by remember { mutableStateOf("") }
    var chosen by remember { mutableStateOf(initialChosen) }
    val shown = projects.filter { it.name.contains(query.trim(), ignoreCase = true) }
    val target = projects.firstOrNull { it.id == chosen }
    DsDialog(
        open, onDismiss, stringResource(Res.string.ds_move_chat_title), wide = true, inline = inline,
        actions = {
            DsButton(stringResource(Res.string.ds_cancel), onDismiss, variant = DsButtonVariant.Secondary)
            DsButton(stringResource(Res.string.ds_move_chat), { chosen?.let { onMove(it); onDismiss() } }, iconEnd = Lucide.FolderInput, enabled = chosen != null)
        },
    ) {
        DsSearch(query, { query = it }, stringResource(Res.string.ds_search_projects))
        Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            if (shown.isEmpty()) Text(stringResource(Res.string.ds_no_projects_match), style = Ds.caption, color = Ds.text3, modifier = Modifier.padding(8.dp))
            shown.forEach { project ->
                val on = chosen == project.id
                val bg by animateColorAsState(if (on) Ds.surface2 else Color.Transparent, DsMotion.fast(), label = "move-bg")
                Row(
                    Modifier.fillMaxWidth().heightIn(min = MinTouch).clip(DsShapes.sm).background(bg).selectable(on, role = Role.RadioButton) { chosen = project.id }.padding(horizontal = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.Folder, 14.dp, Ds.text2)
                    DsText(project.name, Ds.mono, Ds.text, Modifier.weight(1f), singleLine = true)
                    Text(project.workspace, style = Ds.label, color = Ds.text3)
                    AnimatedVisibility(on, enter = scaleIn(DsMotion.spatial()) + fadeIn(DsMotion.fast()), exit = scaleOut(DsMotion.fast()) + fadeOut(DsMotion.fast())) {
                        DsIcon(Lucide.Check, 14.dp, Ds.accent)
                    }
                }
            }
        }
        AnimatedVisibility(target?.shared != null) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                DsIcon(Lucide.Users, 12.dp, Ds.text3, Modifier.padding(top = 2.dp))
                Text(stringResource(Res.string.ds_members_see, target?.shared ?: ""), style = Ds.caption, color = Ds.text3)
            }
        }
    }
}

/** Renaming a chat in place: the name selected, ↵ saves, esc cancels. */
@Composable
fun RenameField(value: String, onSave: (String) -> Unit, onCancel: () -> Unit, modifier: Modifier = Modifier) {
    var name by remember { mutableStateOf(androidx.compose.ui.text.input.TextFieldValue(value, androidx.compose.ui.text.TextRange(0, value.length))) }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
        androidx.compose.foundation.text.BasicTextField(
            name, { name = it },
            Modifier.weight(1f).focusRequester(focus).clip(DsShapes.sm).background(Ds.surface).border(Hairline, Ds.accent, DsShapes.sm).padding(horizontal = 8.dp, vertical = 6.dp)
                .onPreviewKeyEvent { event ->
                    when {
                        event.type != KeyEventType.KeyDown -> false
                        event.key == Key.Enter && name.text.isNotBlank() -> { onSave(name.text.trim()); true }
                        event.key == Key.Escape -> { onCancel(); true }
                        else -> false
                    }
                }
                .describedAs(Res.string.ds_chat_name),
            singleLine = true,
            textStyle = Ds.ui.copy(color = Ds.text),
            cursorBrush = androidx.compose.ui.graphics.SolidColor(Ds.accent),
        )
        Text(stringResource(Res.string.ds_rename_keys), style = Ds.label, color = Ds.text3)
    }
}

/** The crew still working in the background: who, and when to expect it. */
@Composable
fun BackgroundNote(modifier: Modifier = Modifier, eta: String? = null) {
    NoteRow(modifier.semantics { liveRegion = LiveRegionMode.Polite }, Ds.surface) {
        DsSpinner(14.dp, Ds.text2)
        Text(stringResource(Res.string.ds_can_leave), style = Ds.caption, color = Ds.text2, modifier = Modifier.weight(1f))
        if (eta != null) Text(eta, style = Ds.label, color = Ds.text3)
    }
}

data class Alternative(val agent: Crew, val title: String, val detail: String? = null, val external: Boolean = false, val onClick: () -> Unit = {})

/** Something the crew won't do, why, and who or what can help instead. */
@Composable
fun Boundary(title: String, reason: String, modifier: Modifier = Modifier, alternatives: List<Alternative> = emptyList()) {
    DsCard(
        modifier,
        header = {
            DsIcon(Lucide.Shield, 14.dp, Ds.text2)
            DsCardTitle(title)
        },
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(reason, style = Ds.ui, color = Ds.text2)
            alternatives.forEach { alt ->
                Row(
                    Modifier.fillMaxWidth().clip(DsShapes.sm).border(Hairline, Ds.borderStrong, DsShapes.sm).clickable(role = Role.Button, onClick = alt.onClick)
                        .padding(horizontal = 9.dp, vertical = 7.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Mascot(alt.agent, 20.dp)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Text(alt.title, style = Ds.ui, color = Ds.text)
                        if (alt.detail != null) {
                            Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
                                Text(alt.detail, style = Ds.label, color = Ds.text3)
                                if (alt.external) DsIcon(Lucide.ArrowUpRight, 12.dp, Ds.text3)
                            }
                        }
                    }
                    DsIcon(Lucide.ChevronRight, 12.dp, Ds.text3)
                }
            }
        }
    }
}

/** A service the crew needs connected: who needs it and why, what it reads, that it's safe, and connect or later. */
@Composable
fun ConnectPrompt(agent: Crew, icon: NomiGlyph, service: String, why: String, reads: String, onConnect: () -> Unit, modifier: Modifier = Modifier, alternative: String? = null, onLater: (() -> Unit)? = null) {
    DsCard(
        modifier,
        header = {
            Box(Modifier.size(28.dp).clip(DsShapes.sm).background(agent.tint), contentAlignment = Alignment.Center) { DsIcon(icon, 14.dp, Ds.text) }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                Text(stringResource(Res.string.ds_connect_service, service), style = Ds.ui.copy(fontWeight = FontWeight.Medium), color = Ds.text)
                Text(why, style = Ds.label, color = Ds.text3)
            }
        },
        footer = {
            DsText(alternative ?: "", Ds.caption, Ds.text3, Modifier.footerNote(this))
            if (onLater != null) DsButton(stringResource(Res.string.ds_not_now), onLater, variant = DsButtonVariant.Ghost)
            DsButton(stringResource(Res.string.ds_connect), onConnect, iconEnd = Lucide.ArrowUpRight)
        },
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            ConnectLine(Lucide.Eye, Ds.text2, reads)
            ConnectLine(Lucide.ShieldCheck, Ds.accent, stringResource(Res.string.ds_connect_safe))
            ConnectLine(Lucide.Unplug, Ds.text2, stringResource(Res.string.ds_connect_disconnect))
        }
    }
}

@Composable
private fun ConnectLine(icon: NomiGlyph, tint: Color, text: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        DsIcon(icon, 13.dp, tint)
        Text(text, style = Ds.caption, color = Ds.text2)
    }
}

/** Who on the crew is working on this chat now (their shapes moving), and stop all. */
@Composable
fun CrewWorking(crew: List<Crew>, modifier: Modifier = Modifier, onStop: (() -> Unit)? = null) {
    Row(
        modifier.fillMaxWidth().clip(DsShapes.sm).dsOutline(Ds.border).padding(start = 12.dp, end = 8.dp, top = 6.dp, bottom = 6.dp).semantics { liveRegion = LiveRegionMode.Polite },
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        MascotStack(crew, working = true)
        AnimatedContent(crew.size, Modifier.weight(1f), label = "crew-count") {
            Text(pluralStringResource(Res.plurals.ds_crew_working, it, it), style = Ds.caption, color = Ds.text)
        }
        if (onStop != null) DsButton(stringResource(Res.string.ds_stop_all), onStop, variant = DsButtonVariant.GhostDanger, iconStart = Lucide.Square)
    }
}

/** One crew member handed the chat to another: their two shapes, why, and asking the first instead. */
@Composable
fun Handoff(from: StepOwner, to: StepOwner, modifier: Modifier = Modifier, reason: String? = null, onBack: (() -> Unit)? = null) {
    NoteRow(modifier, Color.Transparent, outline = true) {
        Mascot(from.agent, 20.dp)
        DsIcon(Lucide.ArrowRight, 12.dp, Ds.text3)
        Mascot(to.agent, 20.dp, working = true)
        Text(stringResource(Res.string.ds_handed, from.name, to.name), style = Ds.caption, color = Ds.text2)
        Text(reason ?: "", style = Ds.label, color = Ds.text3, modifier = Modifier.weight(1f))
        if (onBack != null) DsTextAction(stringResource(Res.string.ds_ask_instead, from.name), onBack)
    }
}

/** A fact the crew saved to memory, with edit and undo. */
@Composable
fun MemorySaved(fact: String, modifier: Modifier = Modifier, onEdit: (() -> Unit)? = null, onUndo: (() -> Unit)? = null) {
    NoteRow(modifier.semantics { liveRegion = LiveRegionMode.Polite }, Ds.surface) {
        DsIcon(Lucide.BookmarkPlus, 14.dp, Ds.accent)
        Text(stringResource(Res.string.ds_saved_memory, fact), style = Ds.caption, color = Ds.text2, modifier = Modifier.weight(1f))
        if (onEdit != null) DsTextAction(stringResource(Res.string.ds_edit), onEdit)
        if (onUndo != null) DsTextAction(stringResource(Res.string.ds_undo), onUndo)
    }
}

/**
 * A fact from memory this reply used, and where to manage memory. An answer that used several folds them into one
 * line ("From memory: Sari is vegetarian and 3 more") that opens to list the rest.
 */
@Composable
fun MemoryUsed(fact: String, modifier: Modifier = Modifier, onManage: (() -> Unit)? = null, more: List<String> = emptyList()) {
    var open by remember { mutableStateOf(false) }
    val openState = stringResource(if (open) Res.string.ds_expanded else Res.string.ds_collapsed)
    Column(modifier) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), itemVerticalAlignment = Alignment.CenterVertically) {
            Row(
                Modifier.then(
                    if (more.isEmpty()) Modifier
                    else (if (NomiTheme.coarsePointer) Modifier.heightIn(min = MinTouch) else Modifier).clip(DsShapes.xs).clickable(role = Role.Button) { open = !open }.semantics { stateDescription = openState },
                ),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Bookmark, 12.dp, Ds.text3)
                DsText(if (more.isEmpty()) stringResource(Res.string.ds_from_memory, fact) else stringResource(Res.string.ds_from_memory_more, fact, more.size), Ds.caption, Ds.text3)
                if (more.isNotEmpty()) DsChevron(open, 12.dp, Ds.text3)
            }
            if (onManage != null) DsTextAction(stringResource(Res.string.ds_manage), onManage)
        }
        AnimatedVisibility(open && more.isNotEmpty()) {
            Column(Modifier.padding(start = MEMORY_LIST_INDENT, top = MEMORY_LIST_GAP), verticalArrangement = Arrangement.spacedBy(MEMORY_LIST_GAP)) {
                more.forEach { DsText(it, Ds.caption, Ds.text3) }
            }
        }
    }
}

/** Signed out mid-chat: the message wasn't sent but is kept, and signing in again. */
@Composable
fun SessionExpired(onSignIn: () -> Unit, modifier: Modifier = Modifier, draft: String? = null) {
    DsCard(
        modifier.widthIn(max = SESSION_WIDTH),
        background = Ds.surface,
        footer = {
            Box(Modifier.footerNote(this))
            DsButton(stringResource(Res.string.ds_sign_in_again), onSignIn, iconEnd = Lucide.ArrowRight)
        },
    ) {
        Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            DsIcon(Lucide.LogIn, 18.dp, Ds.text2)
            Text(stringResource(Res.string.ds_signed_out), style = Ds.body.copy(fontWeight = FontWeight.Medium), color = Ds.text)
            Text(
                stringResource(Res.string.ds_signed_out_body),
                style = Ds.ui, color = Ds.text2,
            )
            if (draft != null) {
                Row(
                    Modifier.fillMaxWidth().clip(DsShapes.sm).background(Ds.bg).dsOutline(Ds.border).padding(horizontal = 10.dp, vertical = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    DsIcon(Lucide.FilePen, 12.dp, Ds.text3)
                    DsText(draft, Ds.caption, Ds.text2, Modifier.weight(1f), singleLine = true)
                    Text(stringResource(Res.string.ds_draft_kept), style = Ds.label, color = Ds.text3)
                }
            }
        }
    }
}

enum class TaskState { Done, Stopped, Waiting }
data class StoppedTask(val agent: Crew, val title: String, val state: TaskState, val detail: String? = null)

/** The supervisor stopped the crew: each task and where it got to, discard or resume. */
@Composable
fun SupervisorStopped(tasks: List<StoppedTask>, modifier: Modifier = Modifier, meta: String? = null, onDiscard: (() -> Unit)? = null, onResume: (() -> Unit)? = null) {
    DsCard(
        modifier,
        header = {
            Mascot(Crew.Supervisor, 20.dp)
            DsCardTitle(pluralStringResource(Res.plurals.ds_supervisor_stopped, tasks.size, tasks.size))
            if (meta != null) Text(meta, style = Ds.label, color = Ds.text3)
        },
        footer = {
            Text(stringResource(Res.string.ds_nothing_undone), style = Ds.caption, color = Ds.text3, modifier = Modifier.footerNote(this))
            if (onDiscard != null) DsButton(stringResource(Res.string.ds_discard), onDiscard, variant = DsButtonVariant.Ghost)
            if (onResume != null) DsButton(stringResource(Res.string.ds_resume), onResume, variant = DsButtonVariant.Secondary, iconEnd = Lucide.Play)
        },
    ) {
        Column(Modifier.padding(horizontal = 14.dp, vertical = 4.dp)) {
            tasks.forEachIndexed { index, task ->
                if (index > 0) DsRule()
                Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    DsIcon(
                        when (task.state) { TaskState.Done -> Lucide.Check; TaskState.Stopped -> Lucide.Square; TaskState.Waiting -> Lucide.CircleDashed },
                        14.dp, if (task.state == TaskState.Done) Ds.accent else Ds.text3,
                    )
                    Mascot(task.agent, 20.dp)
                    Text(task.title, style = Ds.ui, color = Ds.text, modifier = Modifier.weight(1f))
                    if (task.detail != null) Text(task.detail, style = Ds.label, color = Ds.text3)
                }
            }
        }
    }
}

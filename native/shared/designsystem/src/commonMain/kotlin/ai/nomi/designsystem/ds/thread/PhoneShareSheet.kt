package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.DsToggle
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.chat.ShareScope
import ai.nomi.designsystem.ds.chat.ShareSettings
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_anyone_help_short
import ai.nomi.designsystem.resources.ds_anyone_link_short
import ai.nomi.designsystem.resources.ds_copy_link
import ai.nomi.designsystem.resources.ds_hide_amounts
import ai.nomi.designsystem.resources.ds_hide_amounts_short
import ai.nomi.designsystem.resources.ds_mail
import ai.nomi.designsystem.resources.ds_more
import ai.nomi.designsystem.resources.ds_read_only_link
import ai.nomi.designsystem.resources.ds_share
import ai.nomi.designsystem.resources.ds_this_reply
import ai.nomi.designsystem.resources.ds_what_share
import ai.nomi.designsystem.resources.ds_whole_chat
import org.jetbrains.compose.resources.stringResource

// Flow / Mobile Chat (frontend-new `ds/thread/PhoneShareSheet.svelte`): the phone's share sheet, on phase 1's DsBottomSheet. The share targets open
// through the platform's URI handler, and the phone's own share ("More") is drawn only when the page gives it.

private val ShareGap = 12.dp
private val ShareExcerptPad = 12.dp
private val ShareExcerptLine = 20.sp
private const val SHARE_EXCERPT_LINES = 3
private val ShareRowGap = 12.dp
private val ShareRowLines = 2.dp
private val ShareTargetsTop = 4.dp
private val ShareTargetsGap = 8.dp
private val ShareTargetWidth = 65.dp
private val ShareTargetTile = 52.dp
private val ShareTargetGlyph = 22.dp
private val ShareTargetGap = 6.dp
private val SHARE_TITLE: String
    @Composable get() = stringResource(Res.string.ds_share)
private val SHARE_READ_ONLY: String
    @Composable get() = stringResource(Res.string.ds_read_only_link)
private val SHARE_SCOPE: String
    @Composable get() = stringResource(Res.string.ds_what_share)
private val SHARE_REPLY: String
    @Composable get() = stringResource(Res.string.ds_this_reply)
private val SHARE_CHAT: String
    @Composable get() = stringResource(Res.string.ds_whole_chat)
private val SHARE_MASK: String
    @Composable get() = stringResource(Res.string.ds_hide_amounts)
private val SHARE_MASK_HELP: String
    @Composable get() = stringResource(Res.string.ds_hide_amounts_short)
private val SHARE_ANYONE: String
    @Composable get() = stringResource(Res.string.ds_anyone_link_short)
private val SHARE_ANYONE_HELP: String
    @Composable get() = stringResource(Res.string.ds_anyone_help_short)
private val SHARE_COPY: String
    @Composable get() = stringResource(Res.string.ds_copy_link)
private val SHARE_MAIL: String
    @Composable get() = stringResource(Res.string.ds_mail)
private val MORE: String
    @Composable get() = stringResource(Res.string.ds_more)

/** The characters JavaScript's `encodeURIComponent` leaves alone. */
private const val URI_UNRESERVED = "-_.!~*'()"
private const val HEX = "0123456789ABCDEF"
private const val BYTE_MASK = 0xFF
private const val ASCII_LIMIT = 0x80
private const val NIBBLE_SHIFT = 4
private const val NIBBLE_MASK = 0xF

/** The web's `encodeURIComponent`: UTF-8 percent-encoding of everything but letters, digits and `-_.!~*'()`. */
internal fun encodeUriComponent(value: String): String = buildString {
    for (byte in value.encodeToByteArray()) {
        val code = byte.toInt() and BYTE_MASK
        val char = code.toChar()
        if (code < ASCII_LIMIT && (char.isLetterOrDigit() || char in URI_UNRESERVED)) append(char)
        else append('%').append(HEX[code shr NIBBLE_SHIFT]).append(HEX[code and NIBBLE_MASK])
    }
}

/**
 * Share & delete → Share sheet: a read-only link from a phone. What to share (This reply · Whole chat), what the link shows (the excerpt,
 * masked while Hide amounts and names is on), the two switches, then where to send it: tiles for Copy link (accent), WhatsApp, Telegram and
 * Mail, and More (the phone's own share) when [onMore] is given. When it expires sits at the foot in mono, in lower case; tapping it changes
 * it when [onExpiry] is given.
 */
@Composable
fun PhoneShareSheet(
    open: Boolean,
    excerpt: String,
    chatMessages: Int,
    url: String,
    expiry: String,
    settings: ShareSettings,
    onChange: (ShareSettings) -> Unit,
    onCopy: () -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    onExpiry: (() -> Unit)? = null,
    onMore: (() -> Unit)? = null,
) {
    val uri = LocalUriHandler.current
    val link = encodeUriComponent(url)
    DsBottomSheet(open, onClose, SHARE_TITLE, modifier, subtitle = SHARE_READ_ONLY) {
        Column(PhoneSheetBody, verticalArrangement = Arrangement.spacedBy(ShareGap)) {
            PhoneSegments(
                SHARE_SCOPE,
                listOf(ShareScope.Reply.name to SHARE_REPLY, ShareScope.Chat.name to "$SHARE_CHAT · $chatMessages"),
                settings.scope.name,
            ) { onChange(settings.copy(scope = ShareScope.valueOf(it))) }
            BasicText(
                excerpt,
                Modifier.fillMaxWidth().clip(DsShapes.lg).background(Ds.bg).border(Hairline, Ds.border, DsShapes.lg).padding(ShareExcerptPad),
                style = Ds.phoneSm.copy(color = Ds.text2, lineHeight = ShareExcerptLine),
                maxLines = SHARE_EXCERPT_LINES,
                overflow = TextOverflow.Ellipsis,
            )
            ShareSwitch(SHARE_MASK, SHARE_MASK_HELP, settings.mask) { onChange(settings.copy(mask = it)) }
            ShareSwitch(SHARE_ANYONE, SHARE_ANYONE_HELP, settings.anyone) { onChange(settings.copy(anyone = it)) }
            Row(Modifier.padding(top = ShareTargetsTop), horizontalArrangement = Arrangement.spacedBy(ShareTargetsGap)) {
                ShareTarget(SHARE_COPY, Lucide.Link, accent = true, onClick = onCopy)
                ShareTarget("WhatsApp", Lucide.MessageCircle) { uri.openUri("https://wa.me/?text=$link") }
                ShareTarget("Telegram", Lucide.Send) { uri.openUri("https://t.me/share/url?url=$link") }
                ShareTarget(SHARE_MAIL, Lucide.Mail) { uri.openUri("mailto:?body=$link") }
                if (onMore != null) ShareTarget(MORE, Lucide.Ellipsis, onClick = onMore)
            }
            val foot = Ds.label.copy(color = Ds.text3)
            if (onExpiry != null) {
                var focused by remember { mutableStateOf(false) }
                Box(
                    Modifier
                        .heightIn(min = targetHeight(0.dp))
                        .dsFocusRing(focused, DsShapes.xs, Ds.focus, PhoneSheetRing, PhoneSheetRing)
                        .onFocusChanged { focused = it.isFocused }
                        .clickable(role = Role.Button, onClick = onExpiry),
                    contentAlignment = Alignment.CenterStart,
                ) { BasicText(expiry.lowercase(), style = foot) }
            } else BasicText(expiry.lowercase(), style = foot)
        }
    }
}

@Composable
private fun ShareSwitch(title: String, help: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(ShareRowGap), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(ShareRowLines)) {
            DsText(title, Ds.body, Ds.text)
            DsText(help, Ds.ui, Ds.text3)
        }
        DsHitArea { DsToggle(title, checked, onChange) }
    }
}

/** Where to send the link: a 52 round tile (accent for Copy link) over its name, 65 wide. */
@Composable
private fun ShareTarget(label: String, icon: NomiGlyph, accent: Boolean = false, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Column(
        Modifier
            .width(ShareTargetWidth)
            .dsFocusRing(focused, DsShapes.xl2, Ds.focus, PhoneSheetRing, PhoneSheetRing)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ShareTargetGap),
    ) {
        Box(Modifier.size(ShareTargetTile).clip(DsShapes.xl2).background(if (accent) Ds.accent else Ds.surface2), contentAlignment = Alignment.Center) {
            DsIcon(icon, ShareTargetGlyph, if (accent) Ds.accentInk else Ds.text)
        }
        DsText(label, Ds.label, Ds.text2)
    }
}


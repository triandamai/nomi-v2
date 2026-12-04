package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.ErrorAction
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.ErrorDetail
import ai.nomi.designsystem.ds.AgentByline
import ai.nomi.designsystem.ds.MessageVersion
import ai.nomi.designsystem.ds.mobile.PhoneType
import ai.nomi.designsystem.ds.RELAXED_LINE_HEIGHT
import ai.nomi.designsystem.ds.VersionSwitcher
import ai.nomi.designsystem.ds.chat.CodeBlock
import ai.nomi.designsystem.ds.chat.codeTokens
import ai.nomi.designsystem.ds.chat.DislikeFeedback
import ai.nomi.designsystem.ds.chat.DislikeReason
import ai.nomi.designsystem.ds.chat.FeedbackSent
import ai.nomi.designsystem.ds.chat.RegenerateChoice
import ai.nomi.designsystem.ds.chat.RegenerateMenu
import ai.nomi.designsystem.ds.chat.ReplyFeedback
import ai.nomi.designsystem.ds.chat.ResponseActions
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.ds.mobile.Byline
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import com.mikepenz.markdown.compose.components.markdownComponents
import com.mikepenz.markdown.compose.elements.MarkdownCodeBlock
import com.mikepenz.markdown.compose.elements.MarkdownCodeFence
import com.mikepenz.markdown.model.DefaultMarkdownColors
import com.mikepenz.markdown.model.DefaultMarkdownTypography
import com.mikepenz.markdown.model.markdownDimens
import com.mikepenz.markdown.model.markdownPadding
import com.mikepenz.markdown.annotator.AnnotatorSettings
import com.mikepenz.markdown.annotator.DefaultAnnotatorSettings
import com.mikepenz.markdown.annotator.buildMarkdownAnnotatedString
import com.mikepenz.markdown.compose.LocalMarkdownColors
import com.mikepenz.markdown.compose.LocalMarkdownTypography
import com.mikepenz.markdown.compose.elements.MarkdownBlockQuote
import com.mikepenz.markdown.model.MarkdownAnnotator
import com.mikepenz.markdown.model.markdownAnnotator
import kotlinx.coroutines.launch
import org.intellij.markdown.MarkdownElementTypes
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.LinkInteractionListener
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_retry
import org.jetbrains.compose.resources.stringResource

/** `opacity-40`, and a phone's `opacity-35` (Message controls bRx3K). */
private const val DIMMED_ALPHA = 0.4f
private const val PHONE_DIMMED_ALPHA = 0.35f

/** A phone's prose is 16 on 1.55. */
private const val PHONE_LEADING = 1.55f

/** `:not(pre) > code` is 0.87em. */
private const val INLINE_CODE_EM = 0.87f

private val ReplyGap = 16.dp
private val PhoneReplyGap = 12.dp
private val BylineGap = 8.dp
private val BlockGap = 12.dp
private val ListItemGap = 2.dp
private val ListIndent = 20.dp
private val QuoteIndent = 14.dp
private val NoPadding = 0.dp
private val QuoteBar = PaddingValues.Absolute(left = Hairline / 2)
private val NoteRowGap = 8.dp
private val NoteRowPad = PaddingValues(horizontal = 12.dp, vertical = 8.dp)
private val NoteLineGap = 6.dp
private val NoteBoxIcon = 14.dp
private val NoteLineIcon = 12.dp
private val BarGap = 12.dp
private val FailedGap = 16.dp
private val ActionPad = 2.dp

/**
 * One reply in the thread, its parts 16 apart (a phone's 12): who answered and when in the byline, the version arrows
 * once it was asked for again, then [content] (the reasoning, the prose, notes, the action bar). While the person edits
 * the message it answers the reply dims, since it belongs to the old version.
 */
@Composable
fun AgentReply(
    agent: Crew,
    name: String,
    modifier: Modifier = Modifier,
    meta: String? = null,
    version: MessageVersion? = null,
    dimmed: Boolean = false,
    phone: Boolean = false,
    content: @Composable ColumnScope.() -> Unit = {},
) {
    val fade by animateFloatAsState(if (!dimmed) 1f else if (phone) PHONE_DIMMED_ALPHA else DIMMED_ALPHA, DsMotion.effects(), label = "reply-dim")
    Column(
        modifier.fillMaxWidth().alpha(fade).semantics { contentDescription = name },
        verticalArrangement = Arrangement.spacedBy(if (phone) PhoneReplyGap else ReplyGap),
    ) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(BylineGap), verticalArrangement = Arrangement.spacedBy(BylineGap), itemVerticalAlignment = Alignment.CenterVertically) {
            if (phone) Byline(agent, name, meta = meta) else AgentByline(agent, name, meta = meta)
            if (version != null) VersionSwitcher(version.current, version.total, version.onPrev, version.onNext)
        }
        content()
    }
}

/** What a person says about a reply: "no" to the plain rating, or the reasons, a note and whether the chat goes with them. */
data class Dislike(val reasons: List<DislikeReason>, val note: String, val includeChat: Boolean)

private enum class BarPanel { None, Dislike, Sent }

/**
 * The quiet bar under a finished reply and what opens from it. Like is one tap and taps off again; dislike opens the
 * reasons under the reply, which close into a thank-you once sent; regenerate opens its menu under its button.
 * Each callback answers whether the server took it; nothing changes on screen until it has, except the like, which is
 * put back when it fails. [onRegenerate] and [onShare] left out, their buttons aren't drawn.
 */
@Composable
fun ReplyBar(
    text: String,
    onFeedback: suspend (ReplyFeedback?) -> Boolean,
    onDislike: suspend (Dislike) -> Boolean,
    modifier: Modifier = Modifier,
    meta: String? = null,
    feedback: ReplyFeedback? = null,
    onRegenerate: ((RegenerateChoice.Style) -> Unit)? = null,
    onShare: (() -> Unit)? = null,
    onDelete: (() -> Unit)? = null,
) {
    val scope = rememberCoroutineScope()
    var rated by remember { mutableStateOf(feedback) }
    var panel by remember { mutableStateOf(BarPanel.None) }
    var sentWithChat by remember { mutableStateOf(false) }
    var sending by remember { mutableStateOf(false) }

    fun rate(next: ReplyFeedback) {
        val before = rated
        val value = if (rated == next) null else next
        rated = value
        scope.launch {
            if (!onFeedback(value)) rated = before else panel = if (value == ReplyFeedback.Disliked) BarPanel.Dislike else BarPanel.None
        }
    }

    @Composable
    fun bar(openMenu: (() -> Unit)?) = ResponseActions(
        text, meta = meta, feedback = rated,
        onLike = { rate(ReplyFeedback.Liked) }, onDislike = { rate(ReplyFeedback.Disliked) },
        onShare = onShare, onRegenerate = openMenu, onDelete = onDelete,
    )

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(BarGap)) {
        if (onRegenerate != null) {
            RegenerateMenu({ choice -> if (choice is RegenerateChoice.WithStyle) onRegenerate(choice.style) }) { open, _ -> bar(open) }
        } else {
            bar(null)
        }
        when (panel) {
            BarPanel.Dislike -> DislikeFeedback(
                onSend = { reasons, note, includeChat ->
                    scope.launch {
                        sending = true
                        if (onDislike(Dislike(reasons, note, includeChat))) {
                            sentWithChat = includeChat
                            panel = BarPanel.Sent
                        }
                        sending = false
                    }
                },
                onCancel = { panel = BarPanel.None },
                sending = sending,
            )
            BarPanel.Sent -> FeedbackSent(withChat = sentWithChat)
            BarPanel.None -> Unit
        }
    }
}

/**
 * A turn that failed, in the reply's place: first what happened in plain words (the backend's own sentence), then the
 * Error Callout naming the failure with the next moves, the main one first. [onRetry], when there is one, is that first
 * move; with it `null`, no Retry is drawn. The callout carries only what was reported.
 */
@Composable
fun FailedReply(
    text: String,
    title: String,
    modifier: Modifier = Modifier,
    details: List<ErrorDetail> = emptyList(),
    actions: List<ErrorAction> = emptyList(),
    onRetry: (() -> Unit)? = null,
) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(FailedGap)) {
        DsText(text, Ds.body.copy(lineHeight = RELAXED_LINE_HEIGHT), Ds.text2)
        ErrorCallout(title, details = details, actions = listOfNotNull(onRetry?.let { ErrorAction(stringResource(Res.string.ds_retry), Lucide.RotateCcw, it) }) + actions)
    }
}

enum class TurnNoteKind { Line, Box }
enum class TurnNoteAlign { Start, End }
enum class TurnNoteTone { Quiet, Danger }
data class TurnNoteAction(val label: String, val onClick: () -> Unit)

/**
 * What happened to a turn, kept quietly in the thread. A [TurnNoteKind.Line] is a mono note with a 12 icon, 6 apart; a
 * [TurnNoteKind.Box] folds a recovered failure into one bordered row, padded 12 by 8, with a 14 icon and an optional action.
 */
@Composable
fun TurnNote(
    icon: NomiGlyph,
    text: String,
    modifier: Modifier = Modifier,
    kind: TurnNoteKind = TurnNoteKind.Line,
    align: TurnNoteAlign = TurnNoteAlign.Start,
    tone: TurnNoteTone = TurnNoteTone.Quiet,
    action: TurnNoteAction? = null,
) {
    if (kind == TurnNoteKind.Box) {
        Row(
            modifier.fillMaxWidth().clip(DsShapes.sm).dsOutline(Ds.border, DsShapes.sm).padding(NoteRowPad),
            horizontalArrangement = Arrangement.spacedBy(NoteRowGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ai.nomi.designsystem.ds.DsIcon(icon, NoteBoxIcon, Ds.text3)
            DsText(text, Ds.caption, Ds.text2, Modifier.weight(1f))
            if (action != null) NoteAction(action)
        }
    } else {
        Row(
            modifier.fillMaxWidth(),
            horizontalArrangement = if (align == TurnNoteAlign.End) Arrangement.spacedBy(NoteLineGap, Alignment.End) else Arrangement.spacedBy(NoteLineGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val ink = if (tone == TurnNoteTone.Danger) Ds.danger else Ds.text3
            ai.nomi.designsystem.ds.DsIcon(icon, NoteLineIcon, ink)
            DsText(text, Ds.label, ink)
            if (action != null) NoteAction(action)
        }
    }
}

@Composable
private fun NoteAction(action: TurnNoteAction) {
    Row(
        Modifier.heightIn(min = targetHeight(0.dp)).clip(DsShapes.xs).clickable(role = Role.Button, onClick = action.onClick).padding(horizontal = ActionPad),
        verticalAlignment = Alignment.CenterVertically,
    ) { DsText(action.label, Ds.caption, Ds.text2) }
}

/**
 * A reply's prose as the pen sets it: body 15 on 24 in text-2 (a phone's: 16 on 1.55 in text), paragraphs 12 apart, headings
 * body-size and semibold, lists indented 20, quotes behind a hairline in text-3, inline code in mono on surface-2, fenced
 * code in the chat's code block. The markdown goes through [ProseMarkdown], the app's one parser.
 */
@Composable
fun Prose(markdown: String, modifier: Modifier = Modifier, dimmed: Boolean = false, phone: Boolean = false) {
    val ink = if (phone) Ds.text else Ds.text2
    val base: TextStyle = (if (phone) PhoneType.body.copy(lineHeight = PhoneType.body.fontSize * PHONE_LEADING) else Ds.body.copy(lineHeight = RELAXED_LINE_HEIGHT)).copy(color = ink)
    val heading = base.copy(fontSize = Ds.body.fontSize, fontWeight = FontWeight.SemiBold, color = Ds.text)
    val code = Ds.mono.copy(color = Ds.text)
    val quote = base.copy(color = Ds.text3)
    // The list's own text is the paragraph; `ordered` and `bullet` style only the marker.
    val marker = base.copy(color = Ds.text3)
    val link = TextLinkStyles(style = SpanStyle(color = Ds.text, textDecoration = TextDecoration.Underline))
    val strong = SpanStyle(fontWeight = FontWeight.SemiBold, color = Ds.text)
    val inlineCode = code.copy(fontSize = INLINE_CODE_EM.em)
    val colors = DefaultMarkdownColors(
        text = ink, codeBackground = Ds.surface, inlineCodeBackground = Ds.surface2,
        dividerColor = Ds.border, tableBackground = Color.Transparent,
    )
    val typography = DefaultMarkdownTypography(
        h1 = heading, h2 = heading, h3 = heading, h4 = heading, h5 = heading, h6 = heading,
        text = base, code = code, inlineCode = inlineCode,
        quote = quote, paragraph = base, ordered = marker, bullet = marker, list = base,
        textLink = link, table = Ds.ui.copy(color = ink),
    )
    val uriHandler = LocalUriHandler.current
    val strongAnnotator = remember(strong, link, inlineCode, uriHandler) { strongAnnotator(strong, link, inlineCode.toSpanStyle(), uriHandler) }
    val borderStrong = Ds.borderStrong
    val fade by animateFloatAsState(if (dimmed) DIMMED_ALPHA else 1f, DsMotion.effects(), label = "prose-dim")
    ProseMarkdown(
        content = markdown,
        colors = colors,
        typography = typography,
        annotator = strongAnnotator,
        padding = markdownPadding(
            block = BlockGap, list = NoPadding, listItemTop = ListItemGap, listItemBottom = ListItemGap, listIndent = ListIndent,
            codeBlock = PaddingValues(NoPadding),
            blockQuote = PaddingValues(start = QuoteIndent), blockQuoteText = PaddingValues(NoPadding), blockQuoteBar = QuoteBar,
        ),
        dimens = markdownDimens(dividerThickness = Hairline, blockQuoteThickness = Hairline),
        components = markdownComponents(
            // The bar is border-strong while the quote's own text is text-3: the library draws the bar in the quote's text colour.
            blockQuote = { model ->
                val quoted = model.typography as DefaultMarkdownTypography
                CompositionLocalProvider(
                    LocalMarkdownColors provides colors.copy(text = borderStrong),
                    LocalMarkdownTypography provides quoted.copy(paragraph = quote, quote = quote.copy(color = Color.Unspecified)),
                ) { MarkdownBlockQuote(model.content, model.node, quote.copy(color = Color.Unspecified)) }
            },
            codeFence = { model -> MarkdownCodeFence(model.content, model.node, model.typography.code) { text, language, _ -> CodeBlock(text, language = language, tokens = remember(text) { codeTokens(text) }) } },
            codeBlock = { model -> MarkdownCodeBlock(model.content, model.node, model.typography.code) { text, language, _ -> CodeBlock(text, language = language, tokens = remember(text) { codeTokens(text) }) } },
        ),
        modifier = modifier.alpha(fade),
    )
}

/**
 * Strong text in the pen is 600 in the text colour (the library's own is bold, in the paragraph's colour). What's inside
 * it (links, code) is built the library's way, with the same styles.
 */
private fun strongAnnotator(strong: SpanStyle, link: TextLinkStyles, code: SpanStyle, uriHandler: UriHandler): MarkdownAnnotator {
    lateinit var settings: AnnotatorSettings
    val annotator = markdownAnnotator { content, child ->
        if (child.type != MarkdownElementTypes.STRONG) return@markdownAnnotator false
        pushStyle(strong)
        buildMarkdownAnnotatedString(content, child, settings)
        pop()
        true
    }
    settings = DefaultAnnotatorSettings(
        linkTextSpanStyle = link, codeSpanStyle = code, annotator = annotator,
        linkInteractionListener = LinkInteractionListener { target -> (target as? LinkAnnotation.Url)?.let { uriHandler.openUri(it.url) } },
    )
    return annotator
}

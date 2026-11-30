package ai.nomi.designsystem.ds.thread

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.mikepenz.markdown.compose.Markdown
import com.mikepenz.markdown.compose.components.MarkdownComponents
import com.mikepenz.markdown.compose.components.markdownComponents
import com.mikepenz.markdown.model.MarkdownAnnotator
import com.mikepenz.markdown.model.MarkdownColors
import com.mikepenz.markdown.model.MarkdownDimens
import com.mikepenz.markdown.model.MarkdownPadding
import com.mikepenz.markdown.model.MarkdownTypography
import com.mikepenz.markdown.model.markdownAnnotator
import com.mikepenz.markdown.model.markdownDimens
import com.mikepenz.markdown.model.markdownPadding
import com.mikepenz.markdown.model.rememberMarkdownState

/**
 * Texts up to this long are parsed during composition, so a message has its final height on its first frame (no
 * jump while the thread scrolls); longer ones parse off the main thread.
 */
private const val IMMEDIATE_PARSE_MAX_CHARS = 6_000

/**
 * The one place a reply's markdown is parsed and laid out, with no look of its own: the caller hands it the colours,
 * type, spacing and components. [Prose] gives it the pen's; the feature screens' own markdown still draws through it
 * with theirs.
 */
@Composable
fun ProseMarkdown(
    content: String,
    colors: MarkdownColors,
    typography: MarkdownTypography,
    modifier: Modifier = Modifier,
    padding: MarkdownPadding = markdownPadding(),
    dimens: MarkdownDimens = markdownDimens(),
    components: MarkdownComponents = markdownComponents(),
    annotator: MarkdownAnnotator = markdownAnnotator(),
) {
    val state = rememberMarkdownState(content, retainState = true, immediate = content.length <= IMMEDIATE_PARSE_MAX_CHARS)
    Markdown(
        markdownState = state,
        colors = colors,
        typography = typography,
        padding = padding,
        dimens = dimens,
        components = components,
        annotator = annotator,
        modifier = modifier.fillMaxWidth(),
    )
}

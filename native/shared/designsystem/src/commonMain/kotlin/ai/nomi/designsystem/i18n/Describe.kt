package ai.nomi.designsystem.i18n

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource

/**
 * What a screen reader says for this element, in the person's language: [resource] filled with [args].
 * `semantics {}` runs outside composition, so the text is read here first.
 */
@Composable
fun Modifier.describedAs(resource: StringResource, vararg args: Any, mergeDescendants: Boolean = false): Modifier {
    val text = stringResource(resource, *args)
    return semantics(mergeDescendants) { contentDescription = text }
}

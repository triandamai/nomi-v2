package ai.nomi.designsystem.i18n

import androidx.compose.runtime.Composable
import org.jetbrains.compose.resources.PluralStringResource
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.getPluralString
import org.jetbrains.compose.resources.getString
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

/**
 * Copy a view model hands to its screen without picking the language itself: a string resource (with its
 * arguments), a plural, or text that came from elsewhere as-is (a server's message, a file name). The screen
 * reads it with [resolve], so it follows the app's language, and a change of language, at the moment it shows.
 */
sealed interface UiText {
    data class Res(val resource: StringResource, val args: List<Any> = emptyList()) : UiText
    data class Plural(val resource: PluralStringResource, val quantity: Int, val args: List<Any> = emptyList()) : UiText
    data class Raw(val text: String) : UiText
}

fun uiText(resource: StringResource, vararg args: Any): UiText = UiText.Res(resource, args.toList())

fun uiPlural(resource: PluralStringResource, quantity: Int, vararg args: Any): UiText = UiText.Plural(resource, quantity, args.toList())

@Composable
fun UiText.resolve(): String = when (this) {
    is UiText.Res -> stringResource(resource, *args.toTypedArray())
    is UiText.Plural -> pluralStringResource(resource, quantity, *args.toTypedArray())
    is UiText.Raw -> text
}

/** The text outside composition (tests, notifications): the same words [resolve] shows. */
suspend fun UiText.text(): String = when (this) {
    is UiText.Res -> getString(resource, *args.toTypedArray())
    is UiText.Plural -> getPluralString(resource, quantity, *args.toTypedArray())
    is UiText.Raw -> text
}

/**
 * A string resource read now and filled in later, outside composition: the text a tap sends ("I picked: …"), once
 * the tap says what goes in it. [slots] is how many `%n$s` arguments the string takes.
 */
class TextTemplate internal constructor(private val text: String, private val slots: Int) {
    operator fun invoke(vararg args: Any): String {
        var out = text
        for (i in 0 until slots) out = out.replace(marker(i), args.getOrNull(i)?.toString().orEmpty())
        return out
    }
}

private fun marker(i: Int) = "\u0000$i\u0000"

@Composable
fun textTemplate(resource: StringResource, slots: Int = 1): TextTemplate =
    TextTemplate(stringResource(resource, *Array(slots) { marker(it) }), slots)

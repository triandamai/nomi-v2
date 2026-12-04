package ai.nomi.core

private const val PLACEHOLDER_LENGTH = 2

/** Puts [values] into the `%d` and `%s` of a copy string, in order (common code has no `String.format`). */
fun String.fill(vararg values: Any): String {
    var out = this
    values.forEach { value ->
        val at = listOf(out.indexOf("%d"), out.indexOf("%s")).filter { it >= 0 }.minOrNull() ?: return out
        out = out.substring(0, at) + value + out.substring(at + PLACEHOLDER_LENGTH)
    }
    return out
}

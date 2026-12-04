package ai.nomi.designsystem.i18n

import androidx.compose.ui.text.intl.Locale

/** The languages the app and the backend both speak (`nomi_i18n::Locale`), by their BCP 47 code. */
enum class AppLanguage(val code: String) { English("en"), Indonesian("id") }

/**
 * The device's language when Nomi speaks it, else English. Older Android reports Indonesian as "in",
 * the code it used before ISO renamed it to "id".
 */
fun appLanguage(locale: Locale = Locale.current): AppLanguage = when (locale.language.lowercase()) {
    "id", "in" -> AppLanguage.Indonesian
    else -> AppLanguage.English
}

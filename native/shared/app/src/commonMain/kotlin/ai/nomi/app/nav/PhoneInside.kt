package ai.nomi.app.nav

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.staticCompositionLocalOf

/**
 * How a page tells the shell it is showing a screen of its own, which hides the phone's tab bar while it lasts (the web's `phoneScreen.inside`,
 * set by Profile's open field form). Null outside the shell.
 */
val LocalPhoneInside = staticCompositionLocalOf<((Boolean) -> Unit)?> { null }

/** Marks the phone's tab bar hidden while [inside] holds and this is composed. */
@Composable
fun PhoneInsideEffect(inside: Boolean) {
    val set = LocalPhoneInside.current
    DisposableEffect(inside, set) {
        if (inside) set?.invoke(true)
        onDispose { if (inside) set?.invoke(false) }
    }
}

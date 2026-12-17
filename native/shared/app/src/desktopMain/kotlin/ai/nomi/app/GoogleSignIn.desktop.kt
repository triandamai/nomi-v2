package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.data.NomiEngine
import ai.nomi.network.GOOGLE_DESKTOP_CLIENT_ID
import ai.nomi.network.GOOGLE_DESKTOP_CLIENT_SECRET
import ai.nomi.sdk.NomiException
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.koin.compose.koinInject
import java.awt.Desktop
import java.net.URI

/**
 * Native Desktop Google Sign-In: the Rust SDK owns the localhost loopback listener, PKCE S256,
 * CSRF state, OIDC nonce, Google token exchange, and Nomi backend ID-token sign-in. Kotlin only
 * opens the generated authorization URL in the user's system browser.
 */
@Composable
actual fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)? {
    if (GOOGLE_DESKTOP_CLIENT_ID.isBlank()) return null
    val canBrowse = remember { Desktop.isDesktopSupported() && Desktop.getDesktop().isSupported(Desktop.Action.BROWSE) }
    if (!canBrowse) return null
    val engine = koinInject<NomiEngine>()

    return remember(engine) {
        suspend {
            val flow = engine.get().startDesktopGoogleSignIn(
                clientId = GOOGLE_DESKTOP_CLIENT_ID,
                clientSecret = GOOGLE_DESKTOP_CLIENT_SECRET.ifBlank { null },
            )
            try {
                withContext(Dispatchers.IO) {
                    Desktop.getDesktop().browse(URI(flow.authUrl()))
                }
                flow.awaitCompletion()
                NativeGoogleSignInResult.Completed
            } catch (e: CancellationException) {
                flow.cancel()
                throw e
            } catch (e: NomiException.InvalidArgument) {
                if (e.reason.contains("cancelled", ignoreCase = true) ||
                    e.reason.contains("access_denied", ignoreCase = true)
                ) {
                    NativeGoogleSignInResult.Cancelled
                } else {
                    NativeGoogleSignInResult.Failed(e.reason)
                }
            } finally {
                flow.cancel()
                flow.destroy()
            }
        }
    }
}

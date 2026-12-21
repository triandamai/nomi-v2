package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.network.GOOGLE_DESKTOP_CLIENT_ID
import ai.nomi.network.GOOGLE_DESKTOP_CLIENT_SECRET
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.withContext
import org.koin.compose.koinInject
import java.awt.Desktop
import java.net.URI

@Composable
actual fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)? {
    if (GOOGLE_DESKTOP_CLIENT_ID.isBlank()) return null
    val canBrowse = remember { Desktop.isDesktopSupported() && Desktop.getDesktop().isSupported(Desktop.Action.BROWSE) }
    if (!canBrowse) return null
    val driver = koinInject<ChatCoreDriver>()

    return remember(driver) {
        suspend {
            val started = driver.execute(
                CoreCommand.BeginDesktopGoogleSignIn(
                    clientId = GOOGLE_DESKTOP_CLIENT_ID,
                    clientSecret = GOOGLE_DESKTOP_CLIENT_SECRET.ifBlank { null },
                ),
            )
            val challenge = started.result as? CommandResultData.GoogleChallenge
            if (challenge == null) {
                NativeGoogleSignInResult.Failed("Couldn't start Google sign-in.")
            } else {
                var completed = false
                try {
                    withContext(Dispatchers.IO) {
                        Desktop.getDesktop().browse(URI(challenge.authUrl))
                    }
                    driver.execute(CoreCommand.AwaitDesktopGoogleSignIn)
                    completed = true
                    NativeGoogleSignInResult.Completed
                } catch (e: CoreDriverException) {
                    val msg = e.error.userMessage
                    if (e.error is CoreError.ValidationError &&
                        (msg.contains("cancelled", ignoreCase = true) || msg.contains("access_denied", ignoreCase = true))
                    ) {
                        NativeGoogleSignInResult.Cancelled
                    } else {
                        NativeGoogleSignInResult.Failed(msg)
                    }
                } finally {
                    if (!completed) {
                        withContext(NonCancellable) {
                            runCatching { driver.execute(CoreCommand.CancelGoogleSignIn) }
                        }
                    }
                }
            }
        }
    }
}

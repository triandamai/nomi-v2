package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import kotlinx.coroutines.suspendCancellableCoroutine
import org.koin.compose.koinInject
import platform.Foundation.NSBundle
import kotlin.coroutines.resume

interface IosGoogleSignInProvider {
    fun signIn(
        hashedNonce: String,
        onResult: (idToken: String?, cancelled: Boolean, errorMessage: String?) -> Unit,
    )
}

object IosGoogleSignInBridge {
    var provider: IosGoogleSignInProvider? = null
}

private fun hasConfiguredIosClientId(): Boolean {
    val clientId = NSBundle.mainBundle.objectForInfoDictionaryKey("GIDClientID") as? String
    return !clientId.isNullOrBlank() && !clientId.startsWith("$(")
}

@Composable
actual fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)? {
    val provider = IosGoogleSignInBridge.provider ?: return null
    if (!hasConfiguredIosClientId()) return null
    val driver = koinInject<ChatCoreDriver>()

    return remember(provider, driver) {
        suspend {
            val outcome = driver.execute(CoreCommand.BeginGoogleSignIn("native"))
            val challenge = outcome.result as? CommandResultData.GoogleChallenge
            if (challenge == null) {
                NativeGoogleSignInResult.Failed("Couldn't start Google sign-in.")
            } else {
                suspendCancellableCoroutine<NativeGoogleSignInResult> { cont ->
                    provider.signIn(challenge.hashedNonce) { idToken, cancelled, errorMessage ->
                        if (!cont.isActive) return@signIn
                        val result = when {
                            cancelled -> NativeGoogleSignInResult.Cancelled
                            !idToken.isNullOrBlank() -> NativeGoogleSignInResult.IdToken(
                                idToken = idToken,
                                nonce = challenge.nonce,
                            )
                            else -> NativeGoogleSignInResult.Failed(
                                errorMessage ?: "Google Sign-In failed.",
                            )
                        }
                        cont.resume(result)
                    }
                }
            }
        }
    }
}

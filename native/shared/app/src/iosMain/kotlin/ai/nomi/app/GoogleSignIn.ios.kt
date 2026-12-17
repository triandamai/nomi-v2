package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.sdk.prepareGoogleSignIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import kotlinx.coroutines.suspendCancellableCoroutine
import platform.Foundation.NSBundle
import kotlin.coroutines.resume

/**
 * Bridge registered from Swift (`iOSApp.swift`) so Kotlin/Native can invoke `GoogleSignIn-iOS`
 * natively without cinterop against Swift-only SPM packages.
 */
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

/**
 * Native iOS Google Sign-In via `GoogleSignIn-iOS` bridged from `iOSApp.swift`.
 * Generates the OIDC nonce in Rust (`prepareGoogleSignIn`) and returns the Google ID token.
 */
@Composable
actual fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)? {
    val provider = IosGoogleSignInBridge.provider ?: return null
    if (!hasConfiguredIosClientId()) return null

    return remember(provider) {
        suspend {
            val challenge = prepareGoogleSignIn()
            suspendCancellableCoroutine { cont ->
                provider.signIn(challenge.hashedNonce) { idToken, cancelled, errorMessage ->
                    if (!cont.isActive) return@signIn
                    val result = when {
                        cancelled -> NativeGoogleSignInResult.Cancelled
                        !idToken.isNullOrBlank() -> NativeGoogleSignInResult.IdToken(
                            idToken = idToken,
                            nonce = null,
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

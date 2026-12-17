package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.network.GOOGLE_WEB_CLIENT_ID
import ai.nomi.sdk.prepareGoogleSignIn
import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.credentials.CredentialManager
import androidx.credentials.GetCredentialRequest
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.NoCredentialException
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import com.google.android.libraries.identity.googleid.GoogleIdTokenParsingException

private tailrec fun Context.findActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.findActivity()
    else -> null
}

/**
 * Native Android Google Sign-In via AndroidX Credential Manager and Google Identity Services.
 * Generates the OIDC nonce in Rust (`prepareGoogleSignIn`) and returns the verified ID token.
 */
@Composable
actual fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)? {
    if (GOOGLE_WEB_CLIENT_ID.isBlank()) return null
    val context = LocalContext.current
    val activity = remember(context) { context.findActivity() } ?: return null
    val credentialManager = remember(activity) { CredentialManager.create(activity) }

    return remember(activity, credentialManager) {
        suspend {
            val challenge = prepareGoogleSignIn()
            val option = GetSignInWithGoogleOption.Builder(GOOGLE_WEB_CLIENT_ID)
                .setNonce(challenge.hashedNonce)
                .build()
            val request = GetCredentialRequest.Builder()
                .addCredentialOption(option)
                .build()

            try {
                val response = credentialManager.getCredential(activity, request)
                val credential = GoogleIdTokenCredential.createFrom(response.credential.data)
                NativeGoogleSignInResult.IdToken(
                    idToken = credential.idToken,
                    nonce = challenge.rawNonce,
                )
            } catch (_: GetCredentialCancellationException) {
                NativeGoogleSignInResult.Cancelled
            } catch (_: NoCredentialException) {
                NativeGoogleSignInResult.Failed("No Google account is available on this device.")
            } catch (e: GoogleIdTokenParsingException) {
                NativeGoogleSignInResult.Failed(e.message ?: "Google Sign-In returned an invalid credential.")
            } catch (e: GetCredentialException) {
                NativeGoogleSignInResult.Failed(e.errorMessage?.toString() ?: "Google Sign-In failed.")
            }
        }
    }
}

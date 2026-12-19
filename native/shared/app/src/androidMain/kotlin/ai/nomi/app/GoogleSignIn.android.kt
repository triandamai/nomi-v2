package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.network.GOOGLE_WEB_CLIENT_ID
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
import org.koin.compose.koinInject

private tailrec fun Context.findActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.findActivity()
    else -> null
}

@Composable
actual fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)? {
    if (GOOGLE_WEB_CLIENT_ID.isBlank()) return null
    val context = LocalContext.current
    val activity = remember(context) { context.findActivity() } ?: return null
    val credentialManager = remember(activity) { CredentialManager.create(activity) }
    val driver = koinInject<ChatCoreDriver>()

    return remember(activity, credentialManager, driver) {
        suspend {
            val outcome = driver.execute(CoreCommand.BeginGoogleSignIn("native"))
            val challenge = outcome.result as? CommandResultData.GoogleChallenge
            if (challenge == null) {
                NativeGoogleSignInResult.Failed("Couldn't start Google sign-in.")
            } else {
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
                        nonce = challenge.nonce,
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
}

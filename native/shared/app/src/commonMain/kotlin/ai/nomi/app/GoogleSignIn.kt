package ai.nomi.app

import ai.nomi.data.NativeGoogleSignInResult
import androidx.compose.runtime.Composable

/**
 * Returns a suspend launcher for native Google Sign-In on this platform (Android Credential
 * Manager, iOS GoogleSignIn-iOS, or Desktop localhost loopback OAuth via Rust SDK), or `null`
 * when Google Sign-In isn't configured for this build.
 */
@Composable
expect fun rememberGoogleSignIn(): (suspend () -> NativeGoogleSignInResult)?

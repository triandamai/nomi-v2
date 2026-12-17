package ai.nomi.data

/**
 * Outcome of a native Google Sign-In flow launched by the platform (Android Credential Manager,
 * iOS GoogleSignIn-iOS, or Desktop localhost loopback OAuth via Rust SDK).
 */
sealed interface NativeGoogleSignInResult {
    /** Native Google SDK returned an OIDC ID token and the SDK-generated raw nonce. */
    data class IdToken(val idToken: String, val nonce: String?) : NativeGoogleSignInResult

    /** Desktop loopback flow completed sign-in directly inside the Rust SDK. */
    data object Completed : NativeGoogleSignInResult

    /** The user dismissed or cancelled the Google Sign-In prompt. */
    data object Cancelled : NativeGoogleSignInResult

    /** Native Google Sign-In failed before reaching the Nomi backend. */
    data class Failed(val message: String) : NativeGoogleSignInResult
}

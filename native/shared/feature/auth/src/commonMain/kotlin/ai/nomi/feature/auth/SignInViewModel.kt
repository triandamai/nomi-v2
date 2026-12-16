package ai.nomi.feature.auth

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorEvent
import ai.nomi.data.Executor
import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.data.SessionGate
import ai.nomi.network.EmailCodeError
import ai.nomi.network.EmailCodeException
import ai.nomi.network.SignInResult
import ai.nomi.network.VerificationInfo
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * The password step, then — when the server asks for one — the emailed-code step ([challenge] set).
 * [mustStartOver]: the sign-in expired or locked, so only "Start over" is left. [notice] is a non-error note
 * ("New code sent"). [errorSheet] opens the overlay bottom sheet explaining network, TLS, clock, or server errors.
 */
data class SignInUiState(
    val email: String = "",
    val password: String = "",
    val busy: Boolean = false,
    val error: String? = null,
    val challenge: VerificationInfo? = null,
    val code: String = "",
    val notice: String? = null,
    val mustStartOver: Boolean = false,
    /** The password shows as typed (the field's eye). */
    val showPassword: Boolean = false,
    /** "Forgot password?": asking for a reset link, and [resetSentTo] once it's sent. */
    val forgot: Boolean = false,
    val resetSentTo: String? = null,
    /** Native Google Sign-In prompt is open, or trading its ID token for a Nomi session. */
    val googleBusy: Boolean = false,
    /** A passing note for the snackbar (the web's toast), cleared once shown. */
    val toast: String? = null,
    /** Overlay bottom sheet for classified network, TLS, clock, server, or unexpected errors. */
    val errorSheet: AppErrorEvent? = null,
) {
    /** Which page of the sign-in the person is on, for the transitions between them. */
    val step: SignInStep get() = when {
        challenge != null -> SignInStep.Code
        forgot && resetSentTo != null -> SignInStep.ResetSent
        forgot -> SignInStep.Forgot
        else -> SignInStep.Password
    }
}

enum class SignInStep { Password, Code, Forgot, ResetSent }

const val CODE_LENGTH = 6
private const val SECONDS_PER_MINUTE = 60
private const val MESSAGE_MISSING_FIELDS = "Enter your email and password."
private const val MESSAGE_BAD_CREDENTIALS = "That email and password don't match."

// The code step's copy matches the web's verify page (frontend/messages/en.json, verify_*).
private const val MESSAGE_SIX_DIGITS = "Enter the 6-digit code from the email."
private const val MESSAGE_LOCKED = "Too many wrong codes. Sign in again to get a new one."
private const val MESSAGE_EXPIRED = "This code has expired. Sign in again to get a new one."
private const val MESSAGE_CODE_FAILED = "Couldn't check the code. Try again."
private const val MESSAGE_RESENT = "New code sent. The old one no longer works."
private const val MESSAGE_NO_MORE_CODES = "No more codes can be sent for this sign-in. Start over to try again."
private const val MESSAGE_RESEND_FAILED = "Couldn't send the code email. Try again in a moment."

// "Forgot password?" and Google, worded like the web (frontend/messages/en.json, forgot_* and google_*).
private const val MESSAGE_EMAIL_REQUIRED = "Enter your email."
private const val MESSAGE_RESET_SENT = "Reset link sent."
private const val MESSAGE_GOOGLE_CANCELLED = "Google sign-in was cancelled."
/** The reset email's language; the app speaks English. */
private const val RESET_LANGUAGE = "en"

private fun wrongCodeMessage(left: Int) = "That code isn't right. $left tries left."
private fun waitMessage(seconds: Int) = "Wait $seconds seconds before asking for another code."

/** "We sent a 6-digit code to …" and how long it lasts, for the code step's header. */
fun VerificationInfo.instructions(): String =
    "We sent a $CODE_LENGTH-digit code to $email. Enter it to finish signing in. " +
        "It works for ${expiresIn / SECONDS_PER_MINUTE} minutes; check your spam folder if it isn't there."

/** Signing in routes the whole app: [SessionGate.signedIn] flips and the shell swaps the back stack. */
class SignInViewModel(
    private val gate: SessionGate,
) : ViewModel() {
    private val mutableState = MutableStateFlow(SignInUiState())
    val state: StateFlow<SignInUiState> = mutableState.asStateFlow()

    fun togglePasswordVisible() = mutableState.update { it.copy(showPassword = !it.showPassword) }

    fun toastShown() = mutableState.update { it.copy(toast = null) }

    fun dismissErrorSheet() = mutableState.update { it.copy(errorSheet = null) }

    /** Launches the platform's native Google Sign-In flow and trades the resulting ID token via the Rust SDK. */
    fun continueWithGoogle(signIn: suspend () -> NativeGoogleSignInResult) {
        if (mutableState.value.busy || mutableState.value.googleBusy) return
        mutableState.update { it.copy(googleBusy = true, error = null, errorSheet = null) }
        viewModelScope.launch {
            Executor.run(
                context = "sign-in google",
                onError = { error, _ ->
                    mutableState.update { it.copy(googleBusy = false, errorSheet = AppErrorEvent(error) { continueWithGoogle(signIn) }) }
                },
            ) {
                when (val result = signIn()) {
                    is NativeGoogleSignInResult.IdToken -> {
                        gate.signInWithGoogleIdToken(result.idToken, result.nonce)
                        mutableState.update { it.copy(googleBusy = false) }
                    }
                    NativeGoogleSignInResult.Completed -> {
                        gate.completeExternalSignIn()
                        mutableState.update { it.copy(googleBusy = false) }
                    }
                    NativeGoogleSignInResult.Cancelled -> {
                        mutableState.update { it.copy(googleBusy = false, error = MESSAGE_GOOGLE_CANCELLED, toast = MESSAGE_GOOGLE_CANCELLED) }
                    }
                    is NativeGoogleSignInResult.Failed -> {
                        mutableState.update { it.copy(googleBusy = false, error = result.message, toast = result.message) }
                    }
                }
            }
        }
    }

    /** "Forgot password?": the reset-link step, keeping the email typed so far. */
    fun openForgot() = mutableState.update { it.copy(forgot = true, resetSentTo = null, error = null, errorSheet = null, busy = false) }

    /** Back to the password step from the reset-link steps. */
    fun closeForgot() = mutableState.update { it.copy(forgot = false, resetSentTo = null, error = null, errorSheet = null) }

    /** "Use a different email": back to the reset-link form. */
    fun forgotAgain() = mutableState.update { it.copy(resetSentTo = null, error = null, errorSheet = null) }

    fun sendResetLink() {
        val current = mutableState.value
        if (current.busy) return
        val email = current.email.trim()
        if (email.isEmpty()) {
            mutableState.update { it.copy(error = MESSAGE_EMAIL_REQUIRED) }
            return
        }
        mutableState.update { it.copy(busy = true, error = null, errorSheet = null) }
        viewModelScope.launch {
            Executor.run(
                context = "sign-in forgot-password",
                onError = { error, _ ->
                    mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::sendResetLink)) }
                },
            ) {
                gate.forgotPassword(email, RESET_LANGUAGE)
                mutableState.update { it.copy(busy = false, resetSentTo = email, toast = MESSAGE_RESET_SENT) }
            }
        }
    }

    fun onEmailChange(value: String) = mutableState.update { it.copy(email = value, error = null) }

    fun onPasswordChange(value: String) = mutableState.update { it.copy(password = value, error = null) }

    /** Keeps digits only (pasted codes often carry spaces or dashes), at most [CODE_LENGTH]. */
    fun onCodeChange(value: String) =
        mutableState.update { it.copy(code = value.filter(Char::isDigit).take(CODE_LENGTH), error = null, notice = null) }

    fun submit() {
        val current = mutableState.value
        if (current.busy || current.googleBusy) return
        val email = current.email.trim()
        if (email.isEmpty() || current.password.isEmpty()) {
            mutableState.update { it.copy(error = MESSAGE_MISSING_FIELDS) }
            return
        }
        mutableState.update { it.copy(busy = true, error = null, errorSheet = null) }
        viewModelScope.launch {
            Executor.run(
                context = "sign-in",
                onError = { error, _ ->
                    if (error is AppError.Unauthorized) {
                        mutableState.update { it.copy(busy = false, error = MESSAGE_BAD_CREDENTIALS, toast = MESSAGE_BAD_CREDENTIALS) }
                    } else {
                        mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::submit)) }
                    }
                },
            ) {
                when (val result = gate.signIn(email, current.password)) {
                    is SignInResult.SignedIn -> mutableState.update { it.copy(busy = false, password = "") }
                    is SignInResult.EmailCode -> mutableState.update { it.copy(busy = false, challenge = result.verification, code = "") }
                }
            }
        }
    }

    fun submitCode() {
        val current = mutableState.value
        val challenge = current.challenge ?: return
        if (current.busy || current.mustStartOver) return
        if (current.code.length != CODE_LENGTH) {
            mutableState.update { it.copy(error = MESSAGE_SIX_DIGITS) }
            return
        }
        mutableState.update { it.copy(busy = true, error = null, notice = null, errorSheet = null) }
        viewModelScope.launch {
            Executor.run(
                context = "sign-in verify-code",
                onError = { error, raw ->
                    if (raw is EmailCodeException) {
                        mutableState.update {
                            when (val codeError = raw.error) {
                                is EmailCodeError.WrongCode -> it.copy(busy = false, code = "", error = wrongCodeMessage(codeError.attemptsLeft))
                                EmailCodeError.TooManyAttempts -> it.copy(busy = false, error = MESSAGE_LOCKED, mustStartOver = true)
                                EmailCodeError.Expired -> it.copy(busy = false, error = MESSAGE_EXPIRED, mustStartOver = true)
                                else -> it.copy(busy = false, error = MESSAGE_CODE_FAILED)
                            }
                        }
                    } else {
                        mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::submitCode)) }
                    }
                },
            ) {
                gate.verifyCode(challenge.challengeId, current.code)
                mutableState.update { it.copy(busy = false, password = "", code = "") }
            }
        }
    }

    fun resendCode() {
        val current = mutableState.value
        val challenge = current.challenge ?: return
        if (current.busy || current.mustStartOver) return
        mutableState.update { it.copy(busy = true, error = null, notice = null, errorSheet = null) }
        viewModelScope.launch {
            Executor.run(
                context = "sign-in resend-code",
                onError = { error, raw ->
                    if (raw is EmailCodeException) {
                        mutableState.update {
                            when (val codeError = raw.error) {
                                is EmailCodeError.Wait -> it.copy(busy = false, error = waitMessage(codeError.seconds))
                                EmailCodeError.TooManyCodes -> it.copy(busy = false, error = MESSAGE_NO_MORE_CODES, mustStartOver = true)
                                EmailCodeError.Expired, EmailCodeError.TooManyAttempts ->
                                    it.copy(busy = false, error = MESSAGE_EXPIRED, mustStartOver = true)
                                else -> it.copy(busy = false, error = MESSAGE_RESEND_FAILED)
                            }
                        }
                    } else {
                        mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::resendCode)) }
                    }
                },
            ) {
                val fresh = gate.resendCode(challenge.challengeId)
                mutableState.update { it.copy(busy = false, challenge = fresh, code = "", notice = MESSAGE_RESENT) }
            }
        }
    }

    /** Back to the password step, keeping the email. */
    fun startOver() = mutableState.update { SignInUiState(email = it.email, showPassword = it.showPassword) }
}

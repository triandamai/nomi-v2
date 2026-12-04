package ai.nomi.feature.auth

import ai.nomi.data.GoogleReturn
import ai.nomi.data.GoogleSignInReturns
import ai.nomi.data.SessionGate
import ai.nomi.network.ApiException
import ai.nomi.network.EmailCodeError
import ai.nomi.network.EmailCodeException
import ai.nomi.network.SignInResult
import ai.nomi.network.VerificationInfo
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.appLanguage
import ai.nomi.designsystem.i18n.uiPlural
import ai.nomi.designsystem.i18n.uiText
import androidx.compose.runtime.Composable
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import ai.nomi.feature.auth.resources.Res
import ai.nomi.feature.auth.resources.code_instructions
import ai.nomi.feature.auth.resources.err_bad_credentials
import ai.nomi.feature.auth.resources.err_code_failed
import ai.nomi.feature.auth.resources.err_email_required
import ai.nomi.feature.auth.resources.err_expired
import ai.nomi.feature.auth.resources.err_failed
import ai.nomi.feature.auth.resources.err_forgot_failed
import ai.nomi.feature.auth.resources.err_google_cancelled
import ai.nomi.feature.auth.resources.err_google_failed
import ai.nomi.feature.auth.resources.err_google_unavailable
import ai.nomi.feature.auth.resources.err_locked
import ai.nomi.feature.auth.resources.err_missing_fields
import ai.nomi.feature.auth.resources.err_no_more_codes
import ai.nomi.feature.auth.resources.err_resend_failed
import ai.nomi.feature.auth.resources.err_six_digits
import ai.nomi.feature.auth.resources.err_wait
import ai.nomi.feature.auth.resources.err_wrong_code
import ai.nomi.feature.auth.resources.note_resent
import ai.nomi.feature.auth.resources.note_reset_sent
import org.jetbrains.compose.resources.stringResource

/**
 * The password step, then — when the server asks for one — the emailed-code step ([challenge] set).
 * [mustStartOver]: the sign-in expired or locked, so only "Start over" is left. [notice] is a non-error note
 * ("New code sent").
 */
data class SignInUiState(
    val email: String = "",
    val password: String = "",
    val busy: Boolean = false,
    val error: UiText? = null,
    val challenge: VerificationInfo? = null,
    val code: String = "",
    val notice: UiText? = null,
    val mustStartOver: Boolean = false,
    /** The password shows as typed (the field's eye). */
    val showPassword: Boolean = false,
    /** "Forgot password?": asking for a reset link, and [resetSentTo] once it's sent. */
    val forgot: Boolean = false,
    val resetSentTo: String? = null,
    /** Off to Google's sign-in in the browser, or trading its answer for a session. */
    val googleBusy: Boolean = false,
    /** A passing note for the snackbar (the web's toast), cleared once shown. */
    val toast: UiText? = null,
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
private const val HTTP_UNAUTHORIZED = 401
private val MESSAGE_MISSING_FIELDS = uiText(Res.string.err_missing_fields)
private val MESSAGE_BAD_CREDENTIALS = uiText(Res.string.err_bad_credentials)
private val MESSAGE_FAILED = uiText(Res.string.err_failed)

// The code step's copy matches the web's verify page (frontend/messages/en.json, verify_*).
private val MESSAGE_SIX_DIGITS = uiText(Res.string.err_six_digits)
private val MESSAGE_LOCKED = uiText(Res.string.err_locked)
private val MESSAGE_EXPIRED = uiText(Res.string.err_expired)
private val MESSAGE_CODE_FAILED = uiText(Res.string.err_code_failed)
private val MESSAGE_RESENT = uiText(Res.string.note_resent)
private val MESSAGE_NO_MORE_CODES = uiText(Res.string.err_no_more_codes)
private val MESSAGE_RESEND_FAILED = uiText(Res.string.err_resend_failed)

// "Forgot password?" and Google, worded like the web (frontend/messages/en.json, forgot_* and google_*).
private val MESSAGE_EMAIL_REQUIRED = uiText(Res.string.err_email_required)
private val MESSAGE_FORGOT_FAILED = uiText(Res.string.err_forgot_failed)
private val MESSAGE_RESET_SENT = uiText(Res.string.note_reset_sent)
private val MESSAGE_GOOGLE_CANCELLED = uiText(Res.string.err_google_cancelled)
private val MESSAGE_GOOGLE_UNAVAILABLE = uiText(Res.string.err_google_unavailable)
private val MESSAGE_GOOGLE_FAILED = uiText(Res.string.err_google_failed)
private const val GOOGLE_UNAVAILABLE = "unavailable"
/** The web page that sends the browser on to Google and hands its answer back to the app. */
const val GOOGLE_NATIVE_PATH = "/auth/google/native"
/** Back from the browser without an answer: wait this long for one to arrive before the button stops spinning. */
private const val GOOGLE_RETURN_GRACE_MS = 1_500L

private fun wrongCodeMessage(left: Int) = uiPlural(Res.plurals.err_wrong_code, left, left)
private fun waitMessage(seconds: Int) = uiPlural(Res.plurals.err_wait, seconds, seconds)

/** "We sent a 6-digit code to …" and how long it lasts, for the code step's header. */
@Composable
fun VerificationInfo.instructions(): String =
    stringResource(Res.string.code_instructions, CODE_LENGTH, email, expiresIn / SECONDS_PER_MINUTE)

/** Signing in routes the whole app: [SessionGate.signedIn] flips and the shell swaps the back stack. */
class SignInViewModel(
    private val gate: SessionGate,
    private val webUrl: String,
    googleReturns: Flow<GoogleReturn> = GoogleSignInReturns.flow,
) : ViewModel() {
    private val mutableState = MutableStateFlow(SignInUiState())
    val state: StateFlow<SignInUiState> = mutableState.asStateFlow()
    private var exchanging = false

    init {
        viewModelScope.launch { googleReturns.collect(::onGoogleReturn) }
    }

    /** Where "Continue with Google" opens in the browser. */
    val googleUrl: String get() = webUrl.trimEnd('/') + GOOGLE_NATIVE_PATH

    fun togglePasswordVisible() = mutableState.update { it.copy(showPassword = !it.showPassword) }

    fun toastShown() = mutableState.update { it.copy(toast = null) }

    /** Off to Google: [open] shows [googleUrl] in the browser; the answer comes back through the returns flow. */
    fun continueWithGoogle(open: (String) -> Unit) {
        if (mutableState.value.busy || mutableState.value.googleBusy) return
        mutableState.update { it.copy(googleBusy = true, error = null) }
        try {
            open(googleUrl)
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            mutableState.update { it.copy(googleBusy = false, error = MESSAGE_GOOGLE_FAILED) }
        }
    }

    /** Back in the app: a browser closed without an answer stops the button spinning (the web's `pageshow`). */
    fun onResumed() {
        if (!mutableState.value.googleBusy) return
        viewModelScope.launch {
            delay(GOOGLE_RETURN_GRACE_MS)
            if (!exchanging) mutableState.update { it.copy(googleBusy = false) }
        }
    }

    private suspend fun onGoogleReturn(answer: GoogleReturn) {
        when (answer) {
            is GoogleReturn.Failed -> {
                val message = if (answer.reason == GOOGLE_UNAVAILABLE) MESSAGE_GOOGLE_UNAVAILABLE else MESSAGE_GOOGLE_CANCELLED
                mutableState.update { it.copy(googleBusy = false, error = message, toast = message) }
            }
            is GoogleReturn.Code -> {
                exchanging = true
                mutableState.update { it.copy(googleBusy = true, error = null) }
                try {
                    gate.signInWithGoogle(answer.code, answer.state)
                    mutableState.update { it.copy(googleBusy = false) }
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Exception) {
                    mutableState.update { it.copy(googleBusy = false, error = MESSAGE_GOOGLE_FAILED, toast = MESSAGE_GOOGLE_FAILED) }
                } finally {
                    exchanging = false
                }
            }
        }
    }

    /** "Forgot password?": the reset-link step, keeping the email typed so far. */
    fun openForgot() = mutableState.update { it.copy(forgot = true, resetSentTo = null, error = null, busy = false) }

    /** Back to the password step from the reset-link steps. */
    fun closeForgot() = mutableState.update { it.copy(forgot = false, resetSentTo = null, error = null) }

    /** "Use a different email": back to the reset-link form. */
    fun forgotAgain() = mutableState.update { it.copy(resetSentTo = null, error = null) }

    fun sendResetLink() {
        val current = mutableState.value
        if (current.busy) return
        val email = current.email.trim()
        if (email.isEmpty()) {
            mutableState.update { it.copy(error = MESSAGE_EMAIL_REQUIRED) }
            return
        }
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            val next = try {
                gate.forgotPassword(email, appLanguage().code)
                mutableState.value.copy(busy = false, resetSentTo = email, toast = MESSAGE_RESET_SENT)
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                mutableState.value.copy(busy = false, error = MESSAGE_FORGOT_FAILED, toast = MESSAGE_FORGOT_FAILED)
            }
            mutableState.value = next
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
        mutableState.update { it.copy(busy = true, error = null) }
        viewModelScope.launch {
            val next = try {
                when (val result = gate.signIn(email, current.password)) {
                    is SignInResult.SignedIn -> mutableState.value.copy(busy = false, password = "")
                    is SignInResult.EmailCode -> mutableState.value.copy(busy = false, challenge = result.verification, code = "")
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: ApiException) {
                val message = if (e.status == HTTP_UNAUTHORIZED) MESSAGE_BAD_CREDENTIALS else MESSAGE_FAILED
                mutableState.value.copy(busy = false, error = message, toast = message)
            } catch (_: Exception) {
                mutableState.value.copy(busy = false, error = MESSAGE_FAILED, toast = MESSAGE_FAILED)
            }
            mutableState.value = next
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
        mutableState.update { it.copy(busy = true, error = null, notice = null) }
        viewModelScope.launch {
            val next = try {
                gate.verifyCode(challenge.challengeId, current.code)
                mutableState.value.copy(busy = false, password = "", code = "")
            } catch (e: CancellationException) {
                throw e
            } catch (e: EmailCodeException) {
                when (val error = e.error) {
                    is EmailCodeError.WrongCode -> mutableState.value.copy(busy = false, code = "", error = wrongCodeMessage(error.attemptsLeft))
                    EmailCodeError.TooManyAttempts -> mutableState.value.copy(busy = false, error = MESSAGE_LOCKED, mustStartOver = true)
                    EmailCodeError.Expired -> mutableState.value.copy(busy = false, error = MESSAGE_EXPIRED, mustStartOver = true)
                    else -> mutableState.value.copy(busy = false, error = MESSAGE_CODE_FAILED)
                }
            } catch (_: Exception) {
                mutableState.value.copy(busy = false, error = MESSAGE_CODE_FAILED)
            }
            mutableState.value = next
        }
    }

    fun resendCode() {
        val current = mutableState.value
        val challenge = current.challenge ?: return
        if (current.busy || current.mustStartOver) return
        mutableState.update { it.copy(busy = true, error = null, notice = null) }
        viewModelScope.launch {
            val next = try {
                val fresh = gate.resendCode(challenge.challengeId)
                mutableState.value.copy(busy = false, challenge = fresh, code = "", notice = MESSAGE_RESENT)
            } catch (e: CancellationException) {
                throw e
            } catch (e: EmailCodeException) {
                when (val error = e.error) {
                    is EmailCodeError.Wait -> mutableState.value.copy(busy = false, error = waitMessage(error.seconds))
                    EmailCodeError.TooManyCodes -> mutableState.value.copy(busy = false, error = MESSAGE_NO_MORE_CODES, mustStartOver = true)
                    EmailCodeError.Expired, EmailCodeError.TooManyAttempts ->
                        mutableState.value.copy(busy = false, error = MESSAGE_EXPIRED, mustStartOver = true)
                    else -> mutableState.value.copy(busy = false, error = MESSAGE_RESEND_FAILED)
                }
            } catch (_: Exception) {
                mutableState.value.copy(busy = false, error = MESSAGE_RESEND_FAILED)
            }
            mutableState.value = next
        }
    }

    /** Back to the password step, keeping the email. */
    fun startOver() = mutableState.update { SignInUiState(email = it.email, showPassword = it.showPassword) }
}

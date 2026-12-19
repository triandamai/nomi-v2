package ai.nomi.feature.auth

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorEvent
import ai.nomi.data.Executor
import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.data.VerificationInfo
import ai.nomi.driver.AuthErrorKind
import ai.nomi.driver.AuthStep
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.observeSnapshot
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class SignInUiState(
    val email: String = "",
    val password: String = "",
    val busy: Boolean = false,
    val error: String? = null,
    val challenge: VerificationInfo? = null,
    val code: String = "",
    val notice: String? = null,
    val mustStartOver: Boolean = false,
    val showPassword: Boolean = false,
    val forgot: Boolean = false,
    val resetSentTo: String? = null,
    val googleBusy: Boolean = false,
    val toast: String? = null,
    val errorSheet: AppErrorEvent? = null,
) {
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
private const val MESSAGE_SIX_DIGITS = "Enter the 6-digit code from the email."
private const val MESSAGE_LOCKED = "Too many wrong codes. Sign in again to get a new one."
private const val MESSAGE_EXPIRED = "This code has expired. Sign in again to get a new one."
private const val MESSAGE_CODE_FAILED = "Couldn't check the code. Try again."
private const val MESSAGE_RESENT = "New code sent. The old one no longer works."
private const val MESSAGE_NO_MORE_CODES = "No more codes can be sent for this sign-in. Start over to try again."
private const val MESSAGE_RESEND_FAILED = "Couldn't send the code email. Try again in a moment."
private const val MESSAGE_EMAIL_REQUIRED = "Enter your email."
private const val MESSAGE_RESET_SENT = "Reset link sent."
private const val MESSAGE_GOOGLE_CANCELLED = "Google sign-in was cancelled."
private const val RESET_LANGUAGE = "en"

private fun wrongCodeMessage(left: Int) = "That code isn't right. $left tries left."
private fun waitMessage(seconds: Int) = "Wait $seconds seconds before asking for another code."

fun VerificationInfo.instructions(): String =
    "We sent a $CODE_LENGTH-digit code to $email. Enter it to finish signing in. " +
        "It works for ${expiresIn / SECONDS_PER_MINUTE} minutes; check your spam folder if it isn't there."

class SignInViewModel(
    private val driver: ChatCoreDriver,
) : ViewModel() {
    private val mutableState = MutableStateFlow(SignInUiState())
    val state: StateFlow<SignInUiState> = mutableState.asStateFlow()

    init {
        viewModelScope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.AuthFlow,
                    extract = { (it as? SnapshotData.AuthFlow)?.value },
                    shouldRefresh = { env ->
                        when (env.payload) {
                            is DomainEvent.AuthFlowUpdated,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.UserLoggedOut,
                            -> true
                            else -> false
                        }
                    },
                ).collect { flow ->
                    mutableState.update { cur ->
                        when (flow.step) {
                            AuthStep.AwaitingEmailCode -> {
                                val email = flow.maskedEmail ?: flow.emailHint ?: cur.email
                                cur.copy(
                                    challenge = cur.challenge?.copy(email = email) ?: VerificationInfo(
                                        email = email,
                                        resendIn = (flow.resendAfterSecs ?: 60).toLong(),
                                    ),
                                    googleBusy = flow.googleInProgress,
                                )
                            }
                            AuthStep.SignedIn -> cur.copy(
                                busy = false,
                                googleBusy = false,
                                password = "",
                                code = "",
                                challenge = null,
                            )
                            AuthStep.SignedOut -> cur.copy(
                                challenge = null,
                                googleBusy = flow.googleInProgress,
                            )
                            else -> cur.copy(googleBusy = flow.googleInProgress)
                        }
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun togglePasswordVisible() = mutableState.update { it.copy(showPassword = !it.showPassword) }

    fun toastShown() = mutableState.update { it.copy(toast = null) }

    fun dismissErrorSheet() = mutableState.update { it.copy(errorSheet = null) }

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
                        driver.execute(CoreCommand.SignInWithGoogleIdToken(result.idToken, result.nonce))
                        mutableState.update { it.copy(googleBusy = false) }
                    }
                    NativeGoogleSignInResult.Completed -> {
                        driver.execute(CoreCommand.RestoreSession)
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

    fun openForgot() = mutableState.update { it.copy(forgot = true, resetSentTo = null, error = null, errorSheet = null, busy = false) }

    fun closeForgot() = mutableState.update { it.copy(forgot = false, resetSentTo = null, error = null, errorSheet = null) }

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
                driver.execute(CoreCommand.RequestPasswordReset(email, RESET_LANGUAGE))
                mutableState.update { it.copy(busy = false, resetSentTo = email, toast = MESSAGE_RESET_SENT) }
            }
        }
    }

    fun onEmailChange(value: String) = mutableState.update { it.copy(email = value, error = null) }

    fun onPasswordChange(value: String) = mutableState.update { it.copy(password = value, error = null) }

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
                onError = { error, raw ->
                    val coreErr = (raw as? CoreDriverException)?.error
                    if (coreErr is CoreError.AuthenticationError && coreErr.kind == AuthErrorKind.VerificationRequired) {
                        mutableState.update {
                            it.copy(
                                busy = false,
                                challenge = VerificationInfo(email = email),
                                code = "",
                            )
                        }
                    } else if (error is AppError.Unauthorized) {
                        mutableState.update { it.copy(busy = false, error = MESSAGE_BAD_CREDENTIALS, toast = MESSAGE_BAD_CREDENTIALS) }
                    } else {
                        mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::submit)) }
                    }
                },
            ) {
                driver.execute(CoreCommand.LoginWithPassword(email, current.password))
                val snap = (driver.getSnapshot(SnapshotQuery.AuthFlow).data as? SnapshotData.AuthFlow)?.value
                if (snap?.step == AuthStep.AwaitingEmailCode) {
                    val hint = snap.maskedEmail ?: snap.emailHint ?: email
                    mutableState.update {
                        it.copy(
                            busy = false,
                            challenge = VerificationInfo(
                                email = hint,
                                resendIn = (snap.resendAfterSecs ?: 60).toLong(),
                            ),
                            code = "",
                        )
                    }
                } else {
                    mutableState.update { it.copy(busy = false, password = "") }
                }
            }
        }
    }

    fun submitCode() {
        val current = mutableState.value
        if (current.challenge == null) return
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
                    val coreErr = (raw as? CoreDriverException)?.error
                    if (coreErr is CoreError.AuthenticationError) {
                        mutableState.update {
                            when (coreErr.kind) {
                                AuthErrorKind.WrongCode -> it.copy(
                                    busy = false,
                                    code = "",
                                    error = wrongCodeMessage(coreErr.attemptsLeft ?: 0),
                                )
                                AuthErrorKind.TooManyAttempts -> it.copy(busy = false, error = MESSAGE_LOCKED, mustStartOver = true)
                                AuthErrorKind.CodeExpired -> it.copy(busy = false, error = MESSAGE_EXPIRED, mustStartOver = true)
                                else -> it.copy(busy = false, error = MESSAGE_CODE_FAILED)
                            }
                        }
                    } else {
                        mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::submitCode)) }
                    }
                },
            ) {
                driver.execute(CoreCommand.VerifyEmailCode(current.code))
                mutableState.update { it.copy(busy = false, password = "", code = "", challenge = null) }
            }
        }
    }

    fun resendCode() {
        val current = mutableState.value
        if (current.challenge == null) return
        if (current.busy || current.mustStartOver) return
        mutableState.update { it.copy(busy = true, error = null, notice = null, errorSheet = null) }
        viewModelScope.launch {
            Executor.run(
                context = "sign-in resend-code",
                onError = { error, raw ->
                    val coreErr = (raw as? CoreDriverException)?.error
                    when {
                        coreErr is CoreError.AuthenticationError && coreErr.kind == AuthErrorKind.RateLimited -> {
                            val secs = coreErr.retryAfterSecs
                            mutableState.update {
                                if (secs != null && secs > 0) {
                                    it.copy(busy = false, error = waitMessage(secs))
                                } else {
                                    it.copy(busy = false, error = MESSAGE_NO_MORE_CODES, mustStartOver = true)
                                }
                            }
                        }
                        coreErr is CoreError.RateLimitError -> {
                            val secs = coreErr.retryAfterSecs
                            mutableState.update {
                                if (secs != null && secs > 0) {
                                    it.copy(busy = false, error = waitMessage(secs))
                                } else {
                                    it.copy(busy = false, error = MESSAGE_NO_MORE_CODES, mustStartOver = true)
                                }
                            }
                        }
                        coreErr is CoreError.AuthenticationError &&
                            (coreErr.kind == AuthErrorKind.CodeExpired || coreErr.kind == AuthErrorKind.TooManyAttempts) -> {
                            mutableState.update { it.copy(busy = false, error = MESSAGE_EXPIRED, mustStartOver = true) }
                        }
                        coreErr is CoreError.AuthenticationError -> {
                            mutableState.update { it.copy(busy = false, error = MESSAGE_RESEND_FAILED) }
                        }
                        else -> mutableState.update { it.copy(busy = false, errorSheet = AppErrorEvent(error, onRetry = ::resendCode)) }
                    }
                },
            ) {
                driver.execute(CoreCommand.ResendEmailCode)
                mutableState.update { it.copy(busy = false, code = "", notice = MESSAGE_RESENT) }
            }
        }
    }

    fun startOver() {
        viewModelScope.launch {
            runCatching { driver.execute(CoreCommand.CancelEmailVerification) }
        }
        mutableState.update { SignInUiState(email = it.email, showPassword = it.showPassword) }
    }
}

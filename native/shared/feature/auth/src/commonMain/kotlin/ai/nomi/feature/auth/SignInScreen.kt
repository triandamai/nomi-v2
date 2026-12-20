package ai.nomi.feature.auth

import ai.nomi.designsystem.component.NomiSnackbarHost
import ai.nomi.designsystem.ds.AppErrorBottomSheet
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.v4.AgentMood
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvAuthShell
import ai.nomi.designsystem.v4.NvAuthStep
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvGoogleButton
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvMotion
import ai.nomi.designsystem.v4.NvOtpInput
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import ai.nomi.data.VerificationInfo
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedContentTransitionScope
import androidx.compose.animation.ContentTransform
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.delay

const val SIGN_IN_SCREEN_TAG = "sign-in-screen"
const val SIGN_IN_CODE_FIELD_TAG = "sign-in-code"

private val FieldGap = 14.dp
private val FieldInnerGap = 6.dp
private val FieldTrailingHeight = 32.dp
private val EyeTargetWidth = 40.dp
private val EyeSize = 18.dp
private val SmallIconSize = 14.dp
private val DotSize = 6.dp
private val LinkTarget = 44.dp
private val LinkPadX = 4.dp
private val OrGap = 12.dp
private val ActionGap = 8.dp
private val SnackbarPadding = 16.dp
private const val FILL = 1f
private const val DISABLED_ALPHA = 0.45f
private const val RESEND_TICK_MS = 1_000L

private const val STEP_OUT_MS = 160
private const val STEP_IN_MS = 320
private const val STEP_IN_DELAY_MS = 40
private val StepOutEasing = CubicBezierEasing(0.3f, 0f, 0.8f, 0.15f)
private val StepInEasing = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)
private val StepRise = 14.dp
private val StepDrop = 10.dp
private val StepLeave = 8.dp

private const val FALLBACK_AUTH_ERROR = "Something went wrong while signing in. Please try again."
private const val EXPIRED_FALLBACK = "This code is no longer valid. Start over to get a new one."
private val RawErrorCodePattern = Regex(
    """\b\d{3}\s*[·:|\-–]\s*[a-z0-9_]+\b|\bHTTP\s+\d{3}\b|\bERR_[A-Z0-9_]+\b|Exception:|stack trace|^\s*\d{3}\s*$|^\s*[a-z]+_[a-z_]+\s*$""",
    RegexOption.IGNORE_CASE,
)

private fun plainAuthError(message: String?): String? {
    val trimmed = message?.trim()?.takeIf { it.isNotEmpty() } ?: return null
    return if (RawErrorCodePattern.containsMatchIn(trimmed)) FALLBACK_AUTH_ERROR else trimmed
}

/** What the sign-in pages can do; every action defaults to nothing (for previews). */
data class SignInActions(
    val onEmailChange: (String) -> Unit = {},
    val onPasswordChange: (String) -> Unit = {},
    val onSubmit: () -> Unit = {},
    val onTogglePassword: () -> Unit = {},
    val onCodeChange: (String) -> Unit = {},
    val onSubmitCode: () -> Unit = {},
    val onResendCode: () -> Unit = {},
    val onStartOver: () -> Unit = {},
    val onForgot: () -> Unit = {},
    val onCloseForgot: () -> Unit = {},
    val onSendReset: () -> Unit = {},
    val onForgotAgain: () -> Unit = {},
    /** "Continue with Google"; null where the platform can't bring Google's answer back (desktop). */
    val onGoogle: (() -> Unit)? = null,
    val onDismissErrorSheet: () -> Unit = {},
)

/**
 * The sign-in screen. [signInWithGoogle] launches the platform's native Google Sign-In flow (null: no Google button).
 */
@Composable
fun SignInScreen(
    viewModel: SignInViewModel,
    modifier: Modifier = Modifier,
    signInWithGoogle: (suspend () -> ai.nomi.data.NativeGoogleSignInResult)? = null,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }
    LaunchedEffect(state.toast) {
        val toast = state.toast ?: return@LaunchedEffect
        viewModel.toastShown()
        snackbar.showSnackbar(toast)
    }
    Box(modifier) {
        SignInContent(
            state,
            SignInActions(
                onEmailChange = viewModel::onEmailChange,
                onPasswordChange = viewModel::onPasswordChange,
                onSubmit = viewModel::submit,
                onTogglePassword = viewModel::togglePasswordVisible,
                onCodeChange = viewModel::onCodeChange,
                onSubmitCode = viewModel::submitCode,
                onResendCode = viewModel::resendCode,
                onStartOver = viewModel::startOver,
                onForgot = viewModel::openForgot,
                onCloseForgot = viewModel::closeForgot,
                onSendReset = viewModel::sendResetLink,
                onForgotAgain = viewModel::forgotAgain,
                onGoogle = signInWithGoogle?.let { launch -> { viewModel.continueWithGoogle(launch) } },
                onDismissErrorSheet = viewModel::dismissErrorSheet,
            ),
        )
        NomiSnackbarHost(snackbar, Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(SnackbarPadding))
        AppErrorBottomSheet(
            event = state.errorSheet,
            onDismiss = viewModel::dismissErrorSheet,
        )
    }
}

/**
 * The v4 sign-in screen: a single centered 380dp stage over [NvAuthShell]'s aura wash across both
 * wide and phone windows, with a live 32dp Nomi mascot heading each step.
 */
@Composable
fun SignInContent(state: SignInUiState, actions: SignInActions = SignInActions(), modifier: Modifier = Modifier) {
    val reduced = NomiTheme.reducedMotion
    val density = LocalDensity.current
    val mood = if (state.busy || state.googleBusy) AgentMood.Thinking else AgentMood.Idle
    val error = plainAuthError(state.error)

    NvAuthShell(
        modifier = modifier
            .testTag(SIGN_IN_SCREEN_TAG)
            .background(Nv.bg)
            .imePadding(),
        footer = { AuthFooter() },
    ) {
        AnimatedContent(
            targetState = state.step,
            transitionSpec = { stepTransition(initialState, targetState, reduced, density) },
            label = "sign-in-step",
        ) { step ->
            when (step) {
                SignInStep.Password -> PasswordStep(state, error, mood, actions)
                SignInStep.Code -> state.challenge?.let { CodeStep(state, it, error, mood, actions) }
                SignInStep.Forgot -> ForgotStep(state, error, mood, actions)
                SignInStep.ResetSent -> ResetSentStep(state.resetSentTo.orEmpty(), mood, actions)
            }
        }
    }
}

@Composable
private fun AuthFooter() {
    Row(
        horizontalArrangement = Arrangement.spacedBy(ActionGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(DotSize).clip(CircleShape).background(Nv.accent))
        Text(
            text = "All systems ready · nomi",
            style = NvType.meta,
            color = Nv.text3,
            textAlign = TextAlign.Center,
        )
    }
}

private fun AnimatedContentTransitionScope<SignInStep>.stepTransition(
    from: SignInStep,
    to: SignInStep,
    reduced: Boolean,
    density: Density,
): ContentTransform {
    if (reduced) {
        return (EnterTransition.None togetherWith ExitTransition.None)
            .using(SizeTransform(clip = false) { _, _ -> snap() })
    }
    val back = to == SignInStep.Password || (from == SignInStep.ResetSent && to == SignInStep.Forgot)
    val rise = with(density) { (if (back) -StepDrop else StepRise).roundToPx() }
    val leave = with(density) { (if (back) StepLeave else -StepLeave).roundToPx() }
    val enter = fadeIn(tween(STEP_IN_MS, STEP_IN_DELAY_MS, StepInEasing)) +
        slideInVertically(tween(STEP_IN_MS, STEP_IN_DELAY_MS, StepInEasing)) { rise }
    val exit = fadeOut(tween(STEP_OUT_MS, easing = StepOutEasing)) +
        slideOutVertically(tween(STEP_OUT_MS, easing = StepOutEasing)) { leave }
    return (enter togetherWith exit)
        .using(SizeTransform(clip = false) { _, _ -> tween(STEP_IN_MS, easing = StepInEasing) })
}

@Composable
private fun PasswordStep(
    state: SignInUiState,
    error: String?,
    mood: AgentMood,
    actions: SignInActions,
) {
    NvAuthStep(
        title = "Welcome back",
        subtitle = "Sign in and pick up where your crew left off.",
        mood = mood,
        error = error,
    ) {
        actions.onGoogle?.let { google ->
            NvGoogleButton(
                label = "Continue with Google",
                onClick = google,
                busy = state.googleBusy,
                enabled = !state.busy,
            )
            AuthOrDivider()
        }
        Column(verticalArrangement = Arrangement.spacedBy(FieldGap)) {
            NvInput(
                value = state.email,
                onValueChange = actions.onEmailChange,
                label = "Email",
                placeholder = "you@example.com",
                enabled = !state.busy,
                leadingIcon = Lucide.Mail,
                trailing = { Box(Modifier.size(width = 0.dp, height = FieldTrailingHeight)) },
                keyboardOptions = KeyboardOptions(
                    keyboardType = KeyboardType.Email,
                    imeAction = ImeAction.Next,
                ),
            )
            Column(verticalArrangement = Arrangement.spacedBy(FieldInnerGap)) {
                PasswordField(state, actions)
                AuthLink(
                    label = "Forgot password?",
                    onClick = actions.onForgot,
                    quiet = true,
                    enabled = !state.busy,
                    modifier = Modifier.align(Alignment.End),
                )
            }
            NvButton(
                label = "Log in",
                onClick = actions.onSubmit,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
                enabled = !state.googleBusy,
                loading = state.busy,
                trailingIcon = Lucide.ArrowRight,
            )
        }
    }
}

@Composable
private fun PasswordField(state: SignInUiState, actions: SignInActions) {
    val reduced = NomiTheme.reducedMotion
    val toggleLabel = if (state.showPassword) "Hide password" else "Show password"
    NvInput(
        value = state.password,
        onValueChange = actions.onPasswordChange,
        label = "Password",
        enabled = !state.busy,
        isPassword = !state.showPassword,
        leadingIcon = Lucide.Lock,
        keyboardOptions = KeyboardOptions(
            keyboardType = KeyboardType.Password,
            imeAction = ImeAction.Done,
        ),
        keyboardActions = KeyboardActions(onDone = { actions.onSubmit() }),
        trailing = {
            Box(
                Modifier
                    .size(width = EyeTargetWidth, height = FieldTrailingHeight)
                    .clip(CircleShape)
                    .clickable(
                        enabled = !state.busy,
                        role = Role.Button,
                        onClickLabel = toggleLabel,
                        onClick = actions.onTogglePassword,
                    )
                    .semantics { contentDescription = toggleLabel },
                contentAlignment = Alignment.Center,
            ) {
                AnimatedContent(
                    targetState = state.showPassword,
                    transitionSpec = {
                        if (reduced) {
                            fadeIn(snap()) togetherWith fadeOut(snap())
                        } else {
                            fadeIn(NvMotion.tween(NvMotion.fastMs)) togetherWith
                                fadeOut(NvMotion.tween(NvMotion.fastMs))
                        }
                    },
                    label = "password-eye",
                ) { shown ->
                    DsIcon(if (shown) Lucide.EyeOff else Lucide.Eye, EyeSize, Nv.text3)
                }
            }
        },
    )
}

@Composable
private fun AuthOrDivider() {
    Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(OrGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        HorizontalDivider(Modifier.weight(FILL), color = Nv.border)
        Text(
            text = "OR",
            style = NvType.monoSm.copy(fontSize = 11.sp, letterSpacing = 0.8.sp),
            color = Nv.text3,
        )
        HorizontalDivider(Modifier.weight(FILL), color = Nv.border)
    }
}

@Composable
private fun AuthLink(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    quiet: Boolean = false,
    enabled: Boolean = true,
) {
    Text(
        text = label,
        style = NvType.control.copy(fontWeight = FontWeight.Medium),
        color = if (quiet) Nv.text2 else Nv.accentText,
        modifier = modifier
            .alpha(if (enabled) 1f else DISABLED_ALPHA)
            .clip(NvShapes.xs)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .heightIn(min = LinkTarget)
            .wrapContentHeight()
            .padding(horizontal = LinkPadX),
    )
}

@Composable
private fun ForgotStep(
    state: SignInUiState,
    error: String?,
    mood: AgentMood,
    actions: SignInActions,
) {
    NvAuthStep(
        title = "Forgot your password?",
        subtitle = "Enter your email and we'll send you a link to choose a new one.",
        mood = mood,
        error = error,
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(FieldGap)) {
            NvInput(
                value = state.email,
                onValueChange = actions.onEmailChange,
                label = "Email",
                placeholder = "you@example.com",
                enabled = !state.busy,
                leadingIcon = Lucide.Mail,
                trailing = { Box(Modifier.size(width = 0.dp, height = FieldTrailingHeight)) },
                keyboardOptions = KeyboardOptions(
                    keyboardType = KeyboardType.Email,
                    imeAction = ImeAction.Send,
                ),
                keyboardActions = KeyboardActions(onSend = { actions.onSendReset() }),
            )
            NvButton(
                label = "Send reset link",
                onClick = actions.onSendReset,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
                loading = state.busy,
                trailingIcon = Lucide.ArrowRight,
            )
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(FieldInnerGap, Alignment.CenterHorizontally),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("Have an account?", style = NvType.control, color = Nv.text2)
                AuthLink("Log in", actions.onCloseForgot, enabled = !state.busy)
            }
        }
    }
}

@Composable
private fun ResetSentStep(
    email: String,
    mood: AgentMood,
    actions: SignInActions,
) {
    NvAuthStep(
        title = "Check your email",
        subtitle = "If $email has a Nomi account, a link to choose a new password is on its way. " +
            "It works for an hour. Check your spam folder if it isn't there.",
        mood = mood,
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(ActionGap)) {
            NvButton(
                label = "Back to sign in",
                onClick = actions.onCloseForgot,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
            )
            NvButton(
                label = "Use a different email",
                onClick = actions.onForgotAgain,
                variant = NvButtonVariant.Secondary,
                size = NvButtonSize.Lg,
                fullWidth = true,
            )
        }
    }
}

@Composable
private fun CodeStep(
    state: SignInUiState,
    challenge: VerificationInfo,
    error: String?,
    mood: AgentMood,
    actions: SignInActions,
) {
    var secondsLeft by remember(challenge.email, challenge.sendsLeft, challenge.resendIn) {
        mutableIntStateOf(challenge.resendIn.toInt().coerceAtLeast(0))
    }
    LaunchedEffect(challenge.email, challenge.sendsLeft, challenge.resendIn) {
        while (secondsLeft > 0) {
            delay(RESEND_TICK_MS)
            secondsLeft -= 1
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(ActionGap)) {
        if (!state.mustStartOver) {
            Row(
                Modifier
                    .clip(NvShapes.xs)
                    .clickable(enabled = !state.busy, role = Role.Button, onClick = actions.onStartOver)
                    .heightIn(min = LinkTarget)
                    .padding(end = LinkPadX),
                horizontalArrangement = Arrangement.spacedBy(FieldInnerGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.ArrowLeft, SmallIconSize, Nv.text2)
                Text(state.email, style = NvType.mono, color = Nv.text2)
                Text("· change", style = NvType.meta, color = Nv.text3)
            }
        }
        NvAuthStep(
            title = "Check your email",
            subtitle = if (state.mustStartOver) null else challenge.instructions(),
            mood = mood,
            error = if (state.mustStartOver) error ?: EXPIRED_FALLBACK else error,
            notice = if (state.mustStartOver) null else state.notice,
        ) {
            if (state.mustStartOver) {
                NvButton(
                    label = "Start over",
                    onClick = actions.onStartOver,
                    variant = NvButtonVariant.Primary,
                    size = NvButtonSize.Lg,
                    fullWidth = true,
                )
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(FieldGap)) {
                    Column(verticalArrangement = Arrangement.spacedBy(FieldInnerGap)) {
                        Text(
                            text = "6-digit code",
                            style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                            color = Nv.text2,
                        )
                        NvOtpInput(
                            value = state.code,
                            onValueChange = actions.onCodeChange,
                            enabled = !state.busy,
                            isError = error != null,
                            fieldTag = SIGN_IN_CODE_FIELD_TAG,
                            onComplete = actions.onSubmitCode,
                        )
                    }
                    NvButton(
                        label = "Continue",
                        onClick = actions.onSubmitCode,
                        variant = NvButtonVariant.Primary,
                        size = NvButtonSize.Lg,
                        fullWidth = true,
                        loading = state.busy,
                        trailingIcon = Lucide.ArrowRight,
                    )
                    Column(verticalArrangement = Arrangement.spacedBy(ActionGap)) {
                        Text(
                            text = "Didn't get it? Check your spam folder.",
                            style = NvType.meta.tabular(),
                            color = Nv.text3,
                        )
                        NvButton(
                            label = if (secondsLeft > 0) "Resend in ${secondsLeft}s" else "Send a new code",
                            onClick = actions.onResendCode,
                            variant = NvButtonVariant.Secondary,
                            size = NvButtonSize.Lg,
                            fullWidth = true,
                            enabled = !state.busy && secondsLeft == 0,
                        )
                        NvButton(
                            label = "Start over",
                            onClick = actions.onStartOver,
                            variant = NvButtonVariant.Ghost,
                            size = NvButtonSize.Lg,
                            fullWidth = true,
                            enabled = !state.busy,
                        )
                    }
                }
            }
        }
    }
}

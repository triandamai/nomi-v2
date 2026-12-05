package ai.nomi.feature.auth

import ai.nomi.designsystem.component.NomiSnackbarHost
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.VerificationInfo
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedContentTransitionScope
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.ContentTransform
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val SIGN_IN_SCREEN_TAG = "sign-in-screen"
const val SIGN_IN_CODE_FIELD_TAG = "sign-in-code"

/** Matches frontend-new `AuthLayout.svelte`: two columns on wide screens, clean centered form on phones. */
private val WideBreakpoint = 900.dp
private val OuterPadding = 16.dp
private val ColumnGap = 16.dp
private val BrandPad = 40.dp
private val BrandGap = 24.dp
private val FormMaxWidth = 380.dp
private val PhonePadX = 20.dp
private val PhonePadY = 24.dp
private val FormGap = 20.dp
private val FieldGap = 16.dp
private val FieldInnerGap = 6.dp
private val FieldHeight = 44.dp
private val FieldPadX = 12.dp
private val FieldIconSize = 16.dp
private val ButtonHeight = 44.dp
private val ButtonGap = 8.dp
private val ButtonIconSize = 14.dp
private val GoogleBadgeSize = 18.dp
private val HeadingGap = 6.dp
private val GreetingGap = 10.dp
private val GreetingMascot = 32.dp
private val GreetingPadX = 10.dp
private val GreetingPadY = 6.dp
private val BubbleMascot = 20.dp
private val BubblePadH = 12.dp
private val BubblePadV = 8.dp
private val BubbleGap = 8.dp
private val TrustGap = 16.dp
private val TrustIconSize = 14.dp
private val Hairline = 1.dp
private val DotSize = 6.dp
private val LinkTarget = 44.dp
private val LinkPadX = 4.dp
private val EyeSize = 18.dp
private val OrGap = 12.dp
private val SnackbarPadding = 16.dp
private val HeroSize = 36.sp
private val HeroLine = 42.sp
private const val FILL = 1f
private const val DISABLED_ALPHA = 0.45f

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
 * The sign-in screen. [openGoogle] shows the web's Google hand-off page in the browser (null: no Google button).
 */
@Composable
fun SignInScreen(viewModel: SignInViewModel, modifier: Modifier = Modifier, openGoogle: ((String) -> Unit)? = null) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }
    LaunchedEffect(state.toast) {
        val toast = state.toast ?: return@LaunchedEffect
        viewModel.toastShown()
        snackbar.showSnackbar(toast)
    }
    LifecycleResumeEffect(viewModel) {
        viewModel.onResumed()
        onPauseOrDispose {}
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
                onGoogle = openGoogle?.let { open -> { viewModel.continueWithGoogle(open) } },
                onDismissErrorSheet = viewModel::dismissErrorSheet,
            ),
        )
        NomiSnackbarHost(snackbar, Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(SnackbarPadding))
        ai.nomi.designsystem.ds.AppErrorBottomSheet(
            event = state.errorSheet,
            onDismiss = viewModel::dismissErrorSheet,
        )
    }
}

/**
 * The sign-in screen matching frontend-new (`AuthLayout.svelte` + `sign-in/+page.svelte`):
 * - Wide (`>= 900dp`): brand panel with crew activity on the left, 380dp form column on the right.
 * - Phone (`< 900dp`): clean centered 380dp form column directly on `Ds.bg` with Nomi's greeting pill.
 */
@Composable
fun SignInContent(state: SignInUiState, actions: SignInActions = SignInActions(), modifier: Modifier = Modifier) {
    val reduced = NomiTheme.reducedMotion
    val density = LocalDensity.current
    val formColumn: @Composable () -> Unit = {
        Column(
            Modifier.widthIn(max = FormMaxWidth).fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(FormGap),
        ) {
            NomiGreeting()
            AnimatedContent(
                state.step,
                transitionSpec = { stepTransition(initialState, targetState, reduced, density) },
                label = "sign-in-step",
            ) { step ->
                Column(verticalArrangement = Arrangement.spacedBy(FormGap)) {
                    when (step) {
                        SignInStep.Password -> PasswordStep(state, actions)
                        SignInStep.Code -> state.challenge?.let { CodeStep(state, it, actions) }
                        SignInStep.Forgot -> ForgotStep(state, actions)
                        SignInStep.ResetSent -> ResetSentStep(state.resetSentTo.orEmpty(), actions)
                    }
                }
            }
        }
    }

    BoxWithConstraints(
        modifier
            .fillMaxSize()
            .background(Ds.bg)
            .testTag(SIGN_IN_SCREEN_TAG),
    ) {
        if (maxWidth >= WideBreakpoint) {
            Row(
                Modifier.fillMaxSize().safeDrawingPadding().padding(OuterPadding),
                horizontalArrangement = Arrangement.spacedBy(ColumnGap),
            ) {
                BrandPanel(Modifier.weight(FILL).fillMaxHeight())
                Column(
                    Modifier
                        .weight(FILL)
                        .fillMaxHeight()
                        .imePadding()
                        .verticalScroll(rememberScrollState())
                        .padding(horizontal = BrandPad, vertical = PhonePadY),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.SpaceBetween,
                ) {
                    Spacer(Modifier.height(FormGap))
                    formColumn()
                    AuthFooter(Modifier.padding(top = BrandGap))
                }
            }
        } else {
            Column(
                Modifier
                    .fillMaxSize()
                    .safeDrawingPadding()
                    .imePadding()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = PhonePadX, vertical = PhonePadY),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.SpaceBetween,
            ) {
                Spacer(Modifier.height(FormGap))
                formColumn()
                AuthFooter(Modifier.padding(top = BrandGap))
            }
        }
    }
}

/** `AuthLayout.svelte`'s left brand panel on wide screens: wordmark, hero copy, trust items, and crew activity. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun BrandPanel(modifier: Modifier = Modifier) {
    Column(
        modifier
            .clip(DsShapes.md)
            .background(Ds.accentBg)
            .padding(BrandPad),
        verticalArrangement = Arrangement.spacedBy(BrandGap),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(GreetingGap), verticalAlignment = Alignment.CenterVertically) {
            Mascot(Crew.Nomi, GreetingMascot)
            Text("nomi", style = Ds.display, color = Ds.text)
        }
        Column(Modifier.padding(top = FieldGap), verticalArrangement = Arrangement.spacedBy(OrGap)) {
            Text(
                "One chat, a whole crew.",
                style = Ds.display.copy(fontSize = HeroSize, lineHeight = HeroLine, fontWeight = FontWeight.Medium),
                color = Ds.text,
            )
            Text(
                "Plan your week, track spending, build apps, and keep reminders on schedule — all in one conversation.",
                style = Ds.body,
                color = Ds.text2,
            )
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(TrustGap), verticalArrangement = Arrangement.spacedBy(ButtonGap)) {
            TrustItem(Lucide.Sparkles, "Free to start")
            TrustItem(Lucide.CreditCard, "No card required")
            TrustItem(Lucide.Download, "Export anytime")
        }
        Spacer(Modifier.weight(FILL))
        Column(verticalArrangement = Arrangement.spacedBy(OrGap)) {
            CrewBubble(Crew.Kala, "Reminder set for 4pm", "now")
            CrewBubble(Crew.Dana, "Logged Rp 45k coffee", "2m")
            CrewBubble(Crew.Koda, "Deployed bakery.nomi.app", "07:02")
        }
        Row(
            Modifier.fillMaxWidth().padding(top = FieldGap),
            horizontalArrangement = Arrangement.spacedBy(OrGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            listOf(Crew.Nomi, Crew.Rena, Crew.Koda, Crew.Dana, Crew.Kala, Crew.Sora).forEach { member ->
                Mascot(member, GreetingMascot)
            }
        }
    }
}

@Composable
private fun TrustItem(icon: NomiGlyph, text: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(FieldInnerGap), verticalAlignment = Alignment.CenterVertically) {
        DsIcon(icon, TrustIconSize, Ds.text2)
        Text(text, style = Ds.caption, color = Ds.text2)
    }
}

@Composable
private fun CrewBubble(agent: Crew, text: String, whenLabel: String) {
    Row(
        Modifier
            .clip(DsShapes.md)
            .background(Ds.bg)
            .border(Hairline, Ds.borderStrong, DsShapes.md)
            .padding(horizontal = BubblePadH, vertical = BubblePadV),
        horizontalArrangement = Arrangement.spacedBy(BubbleGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Mascot(agent, BubbleMascot)
        Text(agent.displayName, style = Ds.title, color = Ds.text)
        Text(text, style = Ds.ui, color = Ds.text2)
        Text(whenLabel, style = Ds.label, color = Ds.text3)
    }
}

/** Nomi's greeting above the form (`AuthLayout.svelte`). */
@Composable
private fun NomiGreeting() {
    Row(horizontalArrangement = Arrangement.spacedBy(GreetingGap), verticalAlignment = Alignment.CenterVertically) {
        Mascot(Crew.Nomi, GreetingMascot)
        Text(
            "Hey — I’m Nomi. Ready when you are.",
            style = Ds.caption,
            color = Ds.text2,
            modifier = Modifier
                .clip(DsShapes.md)
                .background(Ds.surface2)
                .padding(horizontal = GreetingPadX, vertical = GreetingPadY),
        )
    }
}

/** Quiet mono status footer (`AuthLayout.svelte`). */
@Composable
private fun AuthFooter(modifier: Modifier = Modifier) {
    Column(
        modifier.widthIn(max = FormMaxWidth).fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(FieldInnerGap),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(ButtonGap), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(DotSize).clip(CircleShape).background(Ds.accent))
            Text("All systems ready · nomi", style = Ds.label, color = Ds.text3, textAlign = TextAlign.Center)
        }
    }
}

private const val STEP_OUT_MS = 160
private const val STEP_IN_MS = 320
private const val STEP_IN_DELAY_MS = 40
private val StepOutEasing = CubicBezierEasing(0.3f, 0f, 0.8f, 0.15f)
private val StepInEasing = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)
private val StepRise = 14.dp
private val StepDrop = 10.dp
private val StepLeave = 8.dp

/** Forward rises in from below; back comes down from above. */
private fun AnimatedContentTransitionScope<SignInStep>.stepTransition(
    from: SignInStep,
    to: SignInStep,
    reduced: Boolean,
    density: Density,
): ContentTransform {
    if (reduced) return (EnterTransition.None togetherWith ExitTransition.None).using(SizeTransform(clip = false) { _, _ -> snap() })
    val back = to == SignInStep.Password || (from == SignInStep.ResetSent && to == SignInStep.Forgot)
    val rise = with(density) { (if (back) -StepDrop else StepRise).roundToPx() }
    val leave = with(density) { (if (back) StepLeave else -StepLeave).roundToPx() }
    val enter = fadeIn(tween(STEP_IN_MS, STEP_IN_DELAY_MS, StepInEasing)) + slideInVertically(tween(STEP_IN_MS, STEP_IN_DELAY_MS, StepInEasing)) { rise }
    val exit = fadeOut(tween(STEP_OUT_MS, easing = StepOutEasing)) + slideOutVertically(tween(STEP_OUT_MS, easing = StepOutEasing)) { leave }
    return (enter togetherWith exit).using(SizeTransform(clip = false) { _, _ -> tween(STEP_IN_MS, easing = StepInEasing) })
}

@Composable
private fun Heading(title: String, subtitle: String) {
    Column(verticalArrangement = Arrangement.spacedBy(HeadingGap)) {
        Text(
            title,
            style = Ds.display.copy(fontWeight = FontWeight.Medium),
            color = Ds.text,
            modifier = Modifier.semantics { heading() },
        )
        Text(subtitle, style = Ds.body, color = Ds.text2)
    }
}

@Composable
private fun ColumnScope.PasswordStep(state: SignInUiState, actions: SignInActions) {
    Heading("Welcome back", "Sign in and pick up where your crew left off.")
    Column(verticalArrangement = Arrangement.spacedBy(FormGap)) {
        actions.onGoogle?.let { google ->
            AuthGoogleButton(onClick = google, busy = state.googleBusy)
            AuthOrDivider()
        }
        Column(verticalArrangement = Arrangement.spacedBy(FieldGap)) {
            AnimatedVisibility(state.error != null, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
                ErrorCallout(
                    title = state.error.orEmpty(),
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
            }
            AuthField(
                label = "Email",
                value = state.email,
                onValueChange = actions.onEmailChange,
                icon = Lucide.Mail,
                placeholder = "you@example.com",
                enabled = !state.busy,
                isError = state.error != null,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email, imeAction = ImeAction.Next),
            )
            Column(verticalArrangement = Arrangement.spacedBy(FieldInnerGap)) {
                PasswordField(state, actions)
                AuthLink(
                    label = "Forgot password?",
                    onClick = actions.onForgot,
                    quiet = true,
                    modifier = Modifier.align(Alignment.End),
                )
            }
            AuthPrimaryButton(
                label = "Log in",
                busy = state.busy,
                busyDescription = "Signing in",
                iconEnd = Lucide.ArrowRight,
                onClick = actions.onSubmit,
            )
        }
    }
}

@Composable
private fun PasswordField(state: SignInUiState, actions: SignInActions) {
    val fadeIn = fadeIn(DsMotion.effects())
    val fadeOut = fadeOut(DsMotion.effects())
    AuthField(
        label = "Password",
        value = state.password,
        onValueChange = actions.onPasswordChange,
        icon = Lucide.Lock,
        enabled = !state.busy,
        isError = state.error != null,
        visualTransformation = if (state.showPassword) VisualTransformation.None else PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { actions.onSubmit() }),
        trailing = {
            Box(
                Modifier
                    .size(LinkTarget)
                    .clip(CircleShape)
                    .clickable(
                        role = Role.Button,
                        onClickLabel = if (state.showPassword) "Hide password" else "Show password",
                        onClick = actions.onTogglePassword,
                    )
                    .semantics { contentDescription = if (state.showPassword) "Hide password" else "Show password" },
                contentAlignment = Alignment.Center,
            ) {
                AnimatedContent(state.showPassword, transitionSpec = { fadeIn togetherWith fadeOut }, label = "password-eye") { shown ->
                    DsIcon(if (shown) Lucide.EyeOff else Lucide.Eye, EyeSize, Ds.text3)
                }
            }
        },
    )
}

/** `AuthField.svelte`: 44dp surface field with leading icon, accent focus border, and danger state. */
@Composable
private fun AuthField(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    icon: NomiGlyph? = null,
    placeholder: String? = null,
    supportingText: String? = null,
    enabled: Boolean = true,
    isError: Boolean = false,
    mono: Boolean = false,
    visualTransformation: VisualTransformation = VisualTransformation.None,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    trailing: (@Composable () -> Unit)? = null,
) {
    var focused by remember { mutableStateOf(false) }
    val borderColor = when {
        isError -> Ds.danger
        focused -> Ds.accent
        else -> Ds.borderStrong
    }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(FieldInnerGap)) {
        Text(label, style = Ds.title, color = Ds.text)
        Row(
            Modifier
                .fillMaxWidth()
                .height(FieldHeight)
                .clip(DsShapes.sm)
                .background(Ds.surface)
                .border(Hairline, borderColor, DsShapes.sm)
                .padding(start = FieldPadX, end = if (trailing != null) 2.dp else FieldPadX),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(GreetingGap),
        ) {
            if (icon != null) {
                DsIcon(icon, FieldIconSize, Ds.text3)
            }
            Box(Modifier.weight(FILL), contentAlignment = Alignment.CenterStart) {
                if (value.isEmpty() && placeholder != null) {
                    Text(placeholder, style = if (mono) Ds.mono else Ds.body, color = Ds.text3)
                }
                BasicTextField(
                    value = value,
                    onValueChange = onValueChange,
                    enabled = enabled,
                    singleLine = true,
                    textStyle = (if (mono) Ds.mono else Ds.body).copy(color = if (enabled) Ds.text else Ds.text2),
                    cursorBrush = SolidColor(Ds.accent),
                    visualTransformation = visualTransformation,
                    keyboardOptions = keyboardOptions,
                    keyboardActions = keyboardActions,
                    modifier = Modifier
                        .fillMaxWidth()
                        .onFocusChanged { focused = it.isFocused }
                        .semantics { contentDescription = label },
                )
            }
            if (trailing != null) {
                trailing()
            } else if (isError) {
                DsIcon(Lucide.CircleAlert, ButtonIconSize, Ds.danger)
            }
        }
        if (!supportingText.isNullOrBlank()) {
            Text(
                supportingText,
                style = Ds.caption,
                color = if (isError) Ds.danger else Ds.text3,
                modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            )
        }
    }
}

/** `GoogleButton.svelte`: 44dp bordered surface with circular `G` badge. */
@Composable
private fun AuthGoogleButton(onClick: () -> Unit, busy: Boolean) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(ButtonHeight)
            .clip(DsShapes.sm)
            .background(Ds.surface)
            .border(Hairline, Ds.borderStrong, DsShapes.sm)
            .clickable(enabled = !busy, role = Role.Button, onClick = onClick)
            .semantics { if (busy) stateDescription = "Opening Google" },
        horizontalArrangement = Arrangement.spacedBy(GreetingGap, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (busy) {
            DsSpinner(ButtonIconSize, Ds.text2)
        } else {
            Box(
                Modifier.size(GoogleBadgeSize).clip(CircleShape).background(Ds.text),
                contentAlignment = Alignment.Center,
            ) {
                Text("G", style = Ds.label.copy(fontWeight = FontWeight.SemiBold), color = Ds.bg)
            }
        }
        Text("Continue with Google", style = Ds.title, color = Ds.text)
    }
}

/** `AuthButton.svelte` (primary): 44dp full-width accent button with arrow or loading spinner. */
@Composable
private fun AuthPrimaryButton(
    label: String,
    onClick: () -> Unit,
    busy: Boolean = false,
    busyDescription: String = "",
    iconEnd: NomiGlyph? = null,
    enabled: Boolean = true,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(ButtonHeight)
            .alpha(if (enabled || busy) 1f else DISABLED_ALPHA)
            .clip(DsShapes.sm)
            .background(Ds.accent)
            .clickable(enabled = enabled && !busy, role = Role.Button, onClick = onClick)
            .semantics { if (busy && busyDescription.isNotEmpty()) stateDescription = busyDescription },
        horizontalArrangement = Arrangement.spacedBy(ButtonGap, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (busy) {
            DsSpinner(ButtonIconSize, Ds.accentInk)
        }
        Text(label, style = Ds.title, color = Ds.accentInk)
        if (iconEnd != null && !busy) {
            DsIcon(iconEnd, ButtonIconSize, Ds.accentInk)
        }
    }
}

/** `AuthButton.svelte` (secondary): 44dp bordered surface button. */
@Composable
private fun AuthSecondaryButton(
    label: String,
    onClick: () -> Unit,
    enabled: Boolean = true,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(ButtonHeight)
            .alpha(if (enabled) 1f else DISABLED_ALPHA)
            .clip(DsShapes.sm)
            .background(Ds.surface)
            .border(Hairline, Ds.borderStrong, DsShapes.sm)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, style = Ds.title, color = Ds.text)
    }
}

/** `AuthLink.svelte`: inline link with 44dp minimum touch target. */
@Composable
private fun AuthLink(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    quiet: Boolean = false,
    enabled: Boolean = true,
) {
    Text(
        label,
        style = Ds.title,
        color = if (quiet) Ds.text2 else Ds.accent,
        modifier = modifier
            .alpha(if (enabled) 1f else DISABLED_ALPHA)
            .clip(DsShapes.xs)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .heightIn(min = LinkTarget)
            .wrapContentHeight()
            .padding(horizontal = LinkPadX),
    )
}

/** `OrDivider.svelte`: hairline either side of quiet mono "or". */
@Composable
private fun AuthOrDivider() {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(OrGap), verticalAlignment = Alignment.CenterVertically) {
        HorizontalDivider(Modifier.weight(FILL), color = Ds.border)
        Text("OR", style = Ds.labelCaps, color = Ds.text3)
        HorizontalDivider(Modifier.weight(FILL), color = Ds.border)
    }
}

/** `forgot-password/+page.svelte`, before sending. */
@Composable
private fun ColumnScope.ForgotStep(state: SignInUiState, actions: SignInActions) {
    Heading("Forgot your password?", "Enter your email and we'll send you a link to choose a new one.")
    Column(verticalArrangement = Arrangement.spacedBy(FieldGap)) {
        AuthField(
            label = "Email",
            value = state.email,
            onValueChange = actions.onEmailChange,
            icon = Lucide.Mail,
            placeholder = "you@example.com",
            enabled = !state.busy,
            isError = state.error != null,
            supportingText = state.error,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email, imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { actions.onSendReset() }),
        )
        AuthPrimaryButton(
            label = "Send reset link",
            busy = state.busy,
            busyDescription = "Sending",
            iconEnd = Lucide.ArrowRight,
            onClick = actions.onSendReset,
        )
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(FieldInnerGap, Alignment.CenterHorizontally), verticalAlignment = Alignment.CenterVertically) {
            Text("Have an account?", style = Ds.ui, color = Ds.text2)
            AuthLink("Log in", actions.onCloseForgot, enabled = !state.busy)
        }
    }
}

/** After sending a reset link (`forgot-password/+page.svelte`). */
@Composable
private fun ColumnScope.ResetSentStep(email: String, actions: SignInActions) {
    Heading(
        "Check your email",
        "If $email has a Nomi account, a link to choose a new password is on its way. It works for an hour. " +
            "Check your spam folder if it isn't there.",
    )
    Column(verticalArrangement = Arrangement.spacedBy(OrGap)) {
        AuthPrimaryButton(label = "Back to sign in", onClick = actions.onCloseForgot)
        AuthSecondaryButton(label = "Use a different email", onClick = actions.onForgotAgain)
    }
}

/** Emailed-code verification step (`verify/+page.svelte`). */
@Composable
private fun ColumnScope.CodeStep(state: SignInUiState, challenge: VerificationInfo, actions: SignInActions) {
    Row(
        Modifier
            .clip(DsShapes.xs)
            .clickable(enabled = !state.busy, role = Role.Button, onClick = actions.onStartOver)
            .heightIn(min = LinkTarget)
            .padding(end = LinkPadX),
        horizontalArrangement = Arrangement.spacedBy(FieldInnerGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.ArrowLeft, ButtonIconSize, Ds.text2)
        Text(state.email, style = Ds.mono, color = Ds.text2)
        Text("· change", style = Ds.caption, color = Ds.text3)
    }
    Heading("Check your email", challenge.instructions())
    Column(verticalArrangement = Arrangement.spacedBy(FieldGap)) {
        if (state.mustStartOver) {
            state.error?.let { ErrorCallout(title = it) }
            AuthPrimaryButton(label = "Start over", onClick = actions.onStartOver)
            return@Column
        }
        AuthField(
            label = "Code",
            value = state.code,
            onValueChange = actions.onCodeChange,
            placeholder = "000000",
            enabled = !state.busy,
            isError = state.error != null,
            supportingText = state.error ?: state.notice,
            mono = true,
            modifier = Modifier.testTag(SIGN_IN_CODE_FIELD_TAG),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword, imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { actions.onSubmitCode() }),
        )
        AuthPrimaryButton(
            label = "Continue",
            busy = state.busy,
            busyDescription = "Checking",
            iconEnd = Lucide.ArrowRight,
            onClick = actions.onSubmitCode,
        )
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text("Didn't get it?", style = Ds.ui, color = Ds.text2)
            AuthLink("Send a new code", actions.onResendCode, enabled = !state.busy)
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text("Wrong email?", style = Ds.ui, color = Ds.text2)
            AuthLink("Start over", actions.onStartOver, quiet = true, enabled = !state.busy)
        }
    }
}

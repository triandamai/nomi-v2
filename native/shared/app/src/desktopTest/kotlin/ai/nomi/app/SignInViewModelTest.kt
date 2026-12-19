package ai.nomi.app

import ai.nomi.data.AppStateStore
import ai.nomi.data.NativeGoogleSignInResult
import ai.nomi.driver.AuthStep
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.feature.auth.SignInStep
import ai.nomi.feature.auth.SignInViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.koin.core.Koin
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class SignInViewModelTest {
    private val graph = TestGraph()
    private lateinit var koin: Koin

    @BeforeTest
    fun start() {
        Dispatchers.setMain(UnconfinedTestDispatcher())
        koin = startKoin { modules(graph.modules) }.koin
        runBlocking { koin.get<AppStateStore>().bootstrap() }
    }

    @AfterTest
    fun stop() {
        stopKoin()
        Dispatchers.resetMain()
    }

    @Test
    fun successful_sign_in_signs_the_app_state_in() {
        val vm = koin.get<SignInViewModel>()
        vm.onEmailChange("a@b.c")
        vm.onPasswordChange("pw")

        vm.submit()

        assertTrue(koin.get<AppStateStore>().signedIn.value)
        assertTrue(graph.driver.executedCommands.contains(CoreCommand.LoginWithPassword("a@b.c", "pw")))
        assertFalse(vm.state.value.busy)
    }

    @Test
    fun email_code_challenge_is_shown_and_nothing_starts() {
        graph.loginHandler = { _, _ ->
            graph.authStep = AuthStep.AwaitingEmailCode
            graph.maskedEmail = "a***@b.c"
            graph.resendAfterSecs = 60
            graph.driver.emitEvent(DomainEventType.AuthFlowUpdated, DomainEvent.AuthFlowUpdated("awaiting_email_code"))
        }
        val vm = koin.get<SignInViewModel>()
        vm.onEmailChange("a@b.c")
        vm.onPasswordChange("pw")

        vm.submit()

        assertEquals("a***@b.c", vm.state.value.challenge?.email)
        assertFalse(koin.get<AppStateStore>().signedIn.value)
    }

    @Test
    fun blank_fields_do_not_call_the_server() {
        val vm = koin.get<SignInViewModel>()

        vm.submit()

        assertNotNull(vm.state.value.error)
        assertTrue(graph.driver.executedCommands.none { it is CoreCommand.LoginWithPassword })
        assertNull(vm.state.value.challenge)
    }

    @Test
    fun forgot_password_sends_a_reset_link_and_can_go_again() {
        val vm = koin.get<SignInViewModel>()
        vm.onEmailChange(" a@b.c ")
        vm.openForgot()
        assertEquals(SignInStep.Forgot, vm.state.value.step)

        vm.sendResetLink()

        assertTrue(graph.driver.executedCommands.contains(CoreCommand.RequestPasswordReset("a@b.c", "en")))
        assertEquals(SignInStep.ResetSent, vm.state.value.step)
        assertEquals("a@b.c", vm.state.value.resetSentTo)
        assertEquals("Reset link sent.", vm.state.value.toast)
        vm.forgotAgain()
        assertEquals(SignInStep.Forgot, vm.state.value.step)
        vm.closeForgot()
        assertEquals(SignInStep.Password, vm.state.value.step)
    }

    @Test
    fun forgot_password_needs_an_email_and_says_when_it_fails() {
        val vm = koin.get<SignInViewModel>()
        vm.openForgot()
        vm.sendResetLink()
        assertEquals("Enter your email.", vm.state.value.error)
        assertTrue(graph.driver.executedCommands.none { it is CoreCommand.RequestPasswordReset })

        graph.forgotError = CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline"))
        vm.onEmailChange("a@b.c")
        vm.sendResetLink()
        assertEquals(SignInStep.Forgot, vm.state.value.step)
        assertNotNull(vm.state.value.errorSheet)
        assertNotNull(vm.state.value.errorSheet?.onRetry)
    }

    @Test
    fun google_native_id_token_signs_in() {
        val vm = koin.get<SignInViewModel>()

        vm.continueWithGoogle { NativeGoogleSignInResult.IdToken(idToken = "id-tok-123", nonce = "raw-nonce-1") }

        assertTrue(graph.driver.executedCommands.contains(CoreCommand.SignInWithGoogleIdToken("id-tok-123", "raw-nonce-1")))
        assertTrue(koin.get<AppStateStore>().signedIn.value)
        assertFalse(vm.state.value.googleBusy)
    }

    @Test
    fun google_desktop_completed_starts_session() {
        graph.userId = "test-user"
        val vm = koin.get<SignInViewModel>()

        vm.continueWithGoogle { NativeGoogleSignInResult.Completed }

        assertTrue(graph.driver.executedCommands.contains(CoreCommand.RestoreSession))
        assertFalse(vm.state.value.googleBusy)
    }

    @Test
    fun a_cancelled_google_sign_in_says_so() {
        val vm = koin.get<SignInViewModel>()
        vm.continueWithGoogle { NativeGoogleSignInResult.Cancelled }

        assertFalse(vm.state.value.googleBusy)
        assertEquals("Google sign-in was cancelled.", vm.state.value.error)
        assertFalse(koin.get<AppStateStore>().signedIn.value)
    }

    @Test
    fun password_can_be_shown_and_hidden() {
        val vm = koin.get<SignInViewModel>()
        vm.togglePasswordVisible()
        assertTrue(vm.state.value.showPassword)
        vm.togglePasswordVisible()
        assertFalse(vm.state.value.showPassword)
    }

    private fun atCodeStep(): SignInViewModel {
        graph.loginHandler = { _, _ ->
            graph.authStep = AuthStep.AwaitingEmailCode
            graph.maskedEmail = "a***@b.c"
            graph.resendAfterSecs = 60
            graph.driver.emitEvent(DomainEventType.AuthFlowUpdated, DomainEvent.AuthFlowUpdated("awaiting_email_code"))
        }
        return koin.get<SignInViewModel>().apply {
            onEmailChange("a@b.c")
            onPasswordChange("pw")
            submit()
        }
    }

    @Test
    fun right_code_signs_in() {
        val vm = atCodeStep()
        vm.onCodeChange(" 12a3-456 ")

        vm.submitCode()

        assertTrue(graph.driver.executedCommands.contains(CoreCommand.VerifyEmailCode("123456")))
        assertTrue(koin.get<AppStateStore>().signedIn.value)
    }

    @Test
    fun code_must_be_six_digits_before_asking_the_server() {
        val vm = atCodeStep()
        vm.onCodeChange("123")

        vm.submitCode()

        assertTrue(graph.driver.executedCommands.none { it is CoreCommand.VerifyEmailCode })
        assertEquals(SIX_DIGITS, vm.state.value.error)
    }

    @Test
    fun wrong_code_says_how_many_tries_are_left_and_stays_on_the_code_step() {
        val vm = atCodeStep()
        graph.verifyCodeError = wrongCodeException(2)
        vm.onCodeChange("000000")

        vm.submitCode()

        assertEquals("That code isn't right. 2 tries left.", vm.state.value.error)
        assertEquals("", vm.state.value.code)
        assertFalse(vm.state.value.mustStartOver)
        assertFalse(koin.get<AppStateStore>().signedIn.value)
    }

    @Test
    fun expired_or_locked_sign_in_can_only_start_over() {
        val vm = atCodeStep()
        graph.verifyCodeError = tooManyAttemptsException()
        vm.onCodeChange("000000")

        vm.submitCode()

        assertTrue(vm.state.value.mustStartOver)
        vm.startOver()
        assertNull(vm.state.value.challenge)
        assertEquals("a@b.c", vm.state.value.email)
        assertEquals("", vm.state.value.password)
        assertTrue(graph.driver.executedCommands.contains(CoreCommand.CancelEmailVerification))
    }

    @Test
    fun resend_replaces_the_challenge_or_explains_the_wait() {
        val vm = atCodeStep()
        vm.resendCode()

        assertTrue(graph.driver.executedCommands.contains(CoreCommand.ResendEmailCode))
        assertEquals("New code sent. The old one no longer works.", vm.state.value.notice)

        graph.resendCodeError = resendWaitException(42)
        vm.resendCode()
        assertEquals("Wait 42 seconds before asking for another code.", vm.state.value.error)
    }

    private companion object {
        const val SIX_DIGITS = "Enter the 6-digit code from the email."
    }
}

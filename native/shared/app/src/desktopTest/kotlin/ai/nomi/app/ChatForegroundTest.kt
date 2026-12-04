package ai.nomi.app

import ai.nomi.data.ChatRepository
import ai.nomi.data.ForegroundChat
import ai.nomi.data.SessionRepository
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.feature.chat.ChatScreen
import ai.nomi.feature.chat.ChatViewModel
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.junit.Rule
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import org.koin.mp.KoinPlatform
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/**
 * The open chat counts as "on screen" (its replies are not unread nor popped up) only while its screen is RESUMED: a
 * minimised / unfocused desktop window or a backgrounded phone app pauses it.
 */
class ChatForegroundTest {
    @get:Rule val rule = createComposeRule()

    private val graph = TestGraph()

    private class ScreenLifecycle : LifecycleOwner {
        val registry = LifecycleRegistry.createUnsafe(this)
        override val lifecycle: Lifecycle get() = registry
    }

    @BeforeTest
    fun start() {
        startKoin { modules(graph.modules) }
    }

    @AfterTest
    fun stop() = stopKoin()

    @Test
    fun the_chat_is_foreground_only_while_its_screen_is_resumed() {
        val koin = KoinPlatform.getKoin()
        val foreground = koin.get<ForegroundChat>()
        val owner = ScreenLifecycle()
        val viewModel = ChatViewModel(CHAT_ID, koin.get<ChatRepository>(), koin.get<SessionRepository>(), foreground)
        rule.runOnIdle { owner.registry.currentState = Lifecycle.State.RESUMED }
        rule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides owner) {
                NomiTheme { ChatScreen(viewModel) }
            }
        }
        rule.runOnIdle { assertEquals(CHAT_ID, foreground.sessionId.value) }

        rule.runOnIdle { owner.registry.currentState = Lifecycle.State.STARTED } // window minimised / app backgrounded
        rule.runOnIdle { assertNull(foreground.sessionId.value) }

        rule.runOnIdle { owner.registry.currentState = Lifecycle.State.RESUMED }
        rule.runOnIdle { assertEquals(CHAT_ID, foreground.sessionId.value) }
    }

    @Test
    fun snackbar_is_suppressed_for_the_currently_open_or_opening_chat() {
        val chatRoute = listOf(ai.nomi.app.nav.Home, ai.nomi.app.nav.Chat(CHAT_ID))
        val homeRoute = listOf(ai.nomi.app.nav.Home)

        // While opening or viewing the chat on the back stack (even before foreground is set).
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.NewReply(CHAT_ID, "Hi", null), chatRoute, foregroundSessionId = null))
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.NeedsYou(CHAT_ID, "Need OK", "approval"), chatRoute, foregroundSessionId = null))
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.ChatDone(CHAT_ID, "Done"), chatRoute, foregroundSessionId = null))
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.ChatFailed(CHAT_ID, "Oops"), chatRoute, foregroundSessionId = null))
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.Notification("Reply", "Hi", "/chat/$CHAT_ID"), chatRoute, foregroundSessionId = null))

        // Embedded chat (e.g. desktop/tablet project workspace) where foreground tracks the open chat.
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.NewReply(CHAT_ID, "Hi", null), homeRoute, foregroundSessionId = CHAT_ID))
        assertEquals(false, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.Notification("Reply", "Hi", "/chat/$CHAT_ID"), homeRoute, foregroundSessionId = CHAT_ID))

        // Signals for a different chat still show.
        assertEquals(true, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.NewReply("other", "Hi", null), chatRoute, foregroundSessionId = CHAT_ID))
        assertEquals(true, shouldShowSignalSnackbar(ai.nomi.data.CompanionSignal.Notification("Other", "Hi", "/chat/other"), chatRoute, foregroundSessionId = CHAT_ID))
    }

    private companion object {
        const val CHAT_ID = "s1"
    }
}

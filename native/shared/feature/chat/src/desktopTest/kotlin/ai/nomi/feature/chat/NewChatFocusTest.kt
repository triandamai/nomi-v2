package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test

private val PhoneWidth = 390.dp
private val DeskWidth = 1280.dp

/** The composer takes focus when the screen opens, unless the pointer is a finger (`onMount` in the web page). */
class NewChatFocusTest {
    @get:Rule val rule = createComposeRule()

    private fun show(coarse: Boolean, width: androidx.compose.ui.unit.Dp) = rule.setContent {
        NomiTheme(dark = false, coarsePointer = coarse) {
            CompositionLocalProvider(LocalWindowWidth provides width) {
                NewChatContent(draft = "", busy = false, error = null, onDraftChange = {}, onSend = {}, onStarter = {}, onBack = {})
            }
        }
    }

    @Test
    fun desktopComposerIsFocusedOnOpen() {
        show(coarse = false, width = DeskWidth)
        rule.waitForIdle()
        rule.onNode(hasSetTextAction()).assertIsFocused()
    }

    @Test
    fun phoneComposerIsFocusedOnOpenWithAMouse() {
        show(coarse = false, width = PhoneWidth)
        rule.waitForIdle()
        rule.onNode(hasSetTextAction()).assertIsFocused()
    }

    @Test
    fun aFingerLeavesTheComposerUnfocused() {
        show(coarse = true, width = PhoneWidth)
        rule.waitForIdle()
        rule.onNode(hasSetTextAction()).assertIsNotFocused()
    }
}

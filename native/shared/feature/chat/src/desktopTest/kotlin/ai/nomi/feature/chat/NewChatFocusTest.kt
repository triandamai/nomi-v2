package ai.nomi.feature.chat

import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.SoftwareKeyboardController
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

private val PhoneWidth = 390.dp
private val DeskWidth = 1280.dp

/** The composer takes focus when the screen opens, unless the pointer is a finger (`onMount` in the web page). */
class NewChatFocusTest {
    @get:Rule val rule = createComposeRule()

    private class RecordingKeyboard : SoftwareKeyboardController {
        var hides = 0
        override fun show() {}
        override fun hide() { hides++ }
    }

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

    @Test
    fun tappingOutsideOrSendingHidesKeyboardOnPhone() {
        val keyboard = RecordingKeyboard()
        var draft by mutableStateOf("")
        var sent = 0
        rule.setContent {
            NomiTheme(dark = false, coarsePointer = true) {
                CompositionLocalProvider(
                    LocalWindowWidth provides PhoneWidth,
                    LocalSoftwareKeyboardController provides keyboard,
                ) {
                    NewChatContent(
                        draft = draft,
                        busy = false,
                        error = null,
                        onDraftChange = { draft = it },
                        onSend = { sent++; draft = "" },
                        onStarter = {},
                        onBack = {},
                    )
                }
            }
        }
        val field = rule.onNode(hasSetTextAction())
        field.requestFocus()
        field.performTextInput("Halo Nomi")
        rule.waitForIdle()
        field.assertIsFocused()

        rule.onNodeWithText("What should the crew pick up?").performClick()
        rule.waitForIdle()
        field.assertIsNotFocused()
        assertEquals(1, keyboard.hides)

        field.requestFocus()
        rule.waitForIdle()
        field.assertIsFocused()

        rule.onNodeWithContentDescription("Send").performClick()
        rule.waitForIdle()
        assertEquals(1, sent)
        field.assertIsNotFocused()
        assertEquals(2, keyboard.hides)
    }
}

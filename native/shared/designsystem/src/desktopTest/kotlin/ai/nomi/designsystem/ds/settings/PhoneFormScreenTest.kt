package ai.nomi.designsystem.ds.settings

import ai.nomi.designsystem.ds.chat.ChatHarness
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Ds
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private val PhoneWidth = 390.dp

/** Typing gets its own screen (frontend-new `settings/phoneSettings.svelte.test.ts`, the form screen cases). */
class PhoneFormScreenTest {
    @get:org.junit.Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    @Test
    fun `shows the back bar, the title with what happens next, the fields and the action at the foot`() {
        var back = 0
        bed.show(PhoneWidth, coarsePointer = true) {
            PhoneFormScreen("Profile", { back++ }, "Display name", sub = "How your name shows across Nomi.", action = { DsText("Save", Ds.phone, Ds.text, androidx.compose.ui.Modifier) }) {
                DsText("the field", Ds.phone, Ds.text)
            }
        }
        rule.onNodeWithText("Display name").assertIsDisplayed()
        rule.onNodeWithText("How your name shows across Nomi.").assertIsDisplayed()
        rule.onNodeWithText("the field").assertIsDisplayed()
        val action = rule.onNodeWithText("Save").fetchSemanticsNode().boundsInRoot
        val field = rule.onNodeWithText("the field").fetchSemanticsNode().boundsInRoot
        assertTrue(action.top > field.bottom, "the action sits under the fields")
        rule.onNode(hasClickAction() and androidx.compose.ui.test.hasText("Profile")).performClick()
        assertEquals(1, back)
    }
}

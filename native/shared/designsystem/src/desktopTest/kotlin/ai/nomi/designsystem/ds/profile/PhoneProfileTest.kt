package ai.nomi.designsystem.ds.profile

import ai.nomi.designsystem.ds.chat.ChatHarness
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertTrue

private val PhoneWidth = 390.dp

/** The phone Profile's person (frontend-new `profile/phoneProfile.svelte.test.ts`, `PhoneProfileHeader`; the photo cases don't apply). */
class PhoneProfileTest {
    @get:org.junit.Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    @Test
    fun `names the page, rounds the picture at 72 and has no photo button`() {
        bed.show(PhoneWidth, coarsePointer = true) { PhoneProfileHeader("Siti Rahayu", "@siti") }
        val title = rule.onNodeWithText("Siti Rahayu")
        assertTrue(title.fetchSemanticsNode().config.contains(SemanticsProperties.Heading))
        rule.onNodeWithText("@siti").assertIsDisplayed()
        val avatar = rule.onNodeWithTag(PHONE_PROFILE_AVATAR_TAG, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val width = with(rule.density) { avatar.width.toDp().value }
        assertTrue(abs(72f - width) <= 1f, "avatar width $width")
        rule.onNodeWithText("SR", useUnmergedTree = true).assertExists()
        // Native has no image picker: nothing to press.
        rule.onAllNodes(hasClickAction()).assertCountEquals(0)
    }

    @Test
    fun `a long name keeps to one line`() {
        val name = "Siti Rahayu Wulandari Pratama Hadiningrat dari Yogyakarta yang namanya sangat panjang"
        bed.show(PhoneWidth, coarsePointer = true) { PhoneProfileHeader(name, "@siti") }
        val box = rule.onNodeWithText(name).fetchSemanticsNode().boundsInRoot
        assertTrue(with(rule.density) { box.right.toDp().value } <= PhoneWidth.value)
    }
}

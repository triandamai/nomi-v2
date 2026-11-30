package ai.nomi.designsystem.ds.chat

import ai.nomi.designsystem.ds.DS_DIALOG_TAG
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.pixelAt
import ai.nomi.designsystem.ds.pixelAtMiddle
import ai.nomi.designsystem.ds.pixelLeftOf
import ai.nomi.designsystem.ds.textStyle
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals

/**
 * Chat responses → Chat management & long threads (frontend-new `chat/threads.svelte.test.ts`): the chat itself can be renamed,
 * pinned, moved into a project, exported or deleted. Long threads keep your place and tell you when something new arrives.
 * Ruling: the date divider's capitals are CSS on the web (its name is "Yesterday"), so here the label is drawn as "YESTERDAY"
 * and named "Yesterday".
 */
@OptIn(ExperimentalTestApi::class)
class ChatThreadsTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String, unmerged: Boolean = true) = rule.onNodeWithText(value, useUnmergedTree = unmerged)
    private fun named(label: String) = rule.onNodeWithContentDescription(label)

    private fun showMenu(onPick: (ChatAction) -> Unit, pinned: Boolean = false) = bed.show {
        ChatMenu(onPick, pinned = pinned) { open, _ -> DsIconButton(Lucide.Ellipsis, "Chat options", open, variant = DsIconButtonVariant.Ghost) }
    }

    @Test
    fun `renames, pins, moves, exports, shares or deletes the chat`() {
        var picked: ChatAction? = null
        showMenu({ picked = it })
        named("Chat options").performClick()
        rule.onNode(hasText("Rename chat") and hasText("F2")).assertExists()
        rule.onNode(hasText("Export") and hasText("md · pdf")).assertExists()
        assertEquals(c(light.danger), text("Delete chat").textStyle().color)
        text("Move to a project", false).performClick()
        assertEquals(ChatAction.Move, picked)
    }

    @Test
    fun `offers to unpin a pinned chat`() {
        showMenu({}, pinned = true)
        named("Chat options").performClick()
        text("Unpin from sidebar", false).assertExists()
    }

    @Test
    fun `renames in place - Enter saves, Escape cancels`() {
        var saved: String? = null
        var cancelled = 0
        bed.show { RenameField("Food spending", { saved = it }, { cancelled++ }) }
        val field = rule.onNode(hasSetTextAction())
        field.assertIsFocused()
        assertColor(c(light.accent), field.pixelLeftOf(rule, 7.5.dp), "field edge (its 8dp padding sits inside the border)")
        text("↵ save · esc cancel").assertExists()
        field.performTextReplacement("Food spending in October")
        field.performKeyInput { pressKey(Key.Enter) }
        assertEquals("Food spending in October", saved)
        field.performKeyInput { pressKey(Key.Escape) }
        assertEquals(1, cancelled)
    }

    @Test
    fun `does not save an empty name`() {
        var saved = 0
        bed.show { RenameField("Food", { saved++ }, {}) }
        val field = rule.onNode(hasSetTextAction())
        field.performTextReplacement("   ")
        field.performKeyInput { pressKey(Key.Enter) }
        assertEquals(0, saved)
    }

    private val projects = listOf(
        MoveProject("p1", "budget-keluarga", "Keluarga workspace", shared = "Keluarga"),
        MoveProject("p2", "salah-daily-tracker", "Personal"),
        MoveProject("p3", "kos-mawar-tenants", "Personal"),
    )

    @Test
    fun `picks a project, says who will see the chat, then moves it`() {
        var open by mutableStateOf(true)
        var moved: String? = null
        bed.show { MoveDialog(open, projects, { moved = it }, { open = false }) }
        rule.onNode(isDialog()).assertExists()
        text("Move chat to a project").assertExists()
        rule.onNodeWithTag(DS_DIALOG_TAG).assertWidthIsEqualTo(440.dp)
        text("Move chat", false).assertIsNotEnabled()
        rule.onNode(hasRole(Role.RadioButton) and hasText("budget-keluarga")).performClick()
        text("Members of Keluarga will see this chat. Your memory and money records stay personal.").assertExists()
        assertEquals(bed.mono, text("budget-keluarga").textStyle().fontFamily)
        rule.onNode(hasRole(Role.RadioButton) and hasText("salah-daily-tracker")).performClick()
        rule.onNode(hasText("Members of Keluarga", substring = true), useUnmergedTree = true).assertDoesNotExist()
        text("Move chat", false).assertIsEnabled().performClick()
        assertEquals("p2", moved)
        rule.onNode(isDialog()).assertDoesNotExist()
    }

    @Test
    fun `filters projects as you search`() {
        bed.show { MoveDialog(true, projects, {}, {}) }
        rule.onNode(hasSetTextAction()).performTextInput("kos")
        rule.onAllNodes(hasRole(Role.RadioButton)).assertCountEquals(1)
    }

    @Test
    fun `jumps to the latest, saying how many replies are new`() {
        var clicked = 0
        bed.show { JumpToLatest(2, { clicked++ }) }
        val button = rule.onNode(hasText("2 new replies"))
        button.assertExists()
        // The float shadow: the page ground just under the pill is not the plain ground.
        assertNotEquals(c(light.bg), button.pixelAtBelow())
        button.performClick()
        assertEquals(1, clicked)
    }

    private fun androidx.compose.ui.test.SemanticsNodeInteraction.pixelAtBelow() = pixelAt(rule, 20.dp, with(rule.density) { fetchSemanticsNode().size.height.toDp() } + 2.dp)

    @Test
    fun `says "Jump to latest" when nothing is new`() {
        bed.show { JumpToLatest(0, {}) }
        rule.onNode(hasText("Jump to latest")).assertExists()
    }

    @Test
    fun `marks what arrived while you were away in mint`() {
        bed.show { NewDivider(2) }
        named("NEW · 2 replies while you were away").assertExists()
        assertEquals(c(light.accent), text("NEW · 2 replies while you were away").textStyle().color)
    }

    @Test
    fun `loads older messages honestly`() {
        bed.show { LoadingOlder() }
        text("Loading older messages…").assertExists()
    }

    @Test
    fun `divides days quietly`() {
        bed.show { DateDivider("Yesterday") }
        named("Yesterday").assertExists()
        text("YESTERDAY").assertExists()
        assertColor(c(light.border), text("YESTERDAY").pixelLeftOf(rule, 15.dp), "rule")
    }
}

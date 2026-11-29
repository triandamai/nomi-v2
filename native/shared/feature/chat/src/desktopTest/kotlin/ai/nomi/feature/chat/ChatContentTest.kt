package ai.nomi.feature.chat

import ai.nomi.data.ChatState
import ai.nomi.data.MESSAGE_STATUS_FAILED
import ai.nomi.data.MESSAGE_STATUS_SENT
import ai.nomi.data.Message
import ai.nomi.designsystem.generated.NomiPenColors
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.unit.dp
import kotlinx.datetime.TimeZone
import org.junit.Rule
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private const val PARAGRAPHS = 200
private const val CHANNEL_TOLERANCE = 3f / 255f
private val PhoneWidth = 390.dp
private val PhoneHeight = 844.dp
private val DeskWidth = 1280.dp
private val DeskHeight = 820.dp
/** The design system's phone composer bar and its pill (`ds/thread/Composer.kt`). */
private const val PHONE_COMPOSER_TAG = "phone-composer"
private const val PHONE_PILL_TAG = "phone-composer-pill"
/** Inside the phone composer's pill, short of its 14 start padding. */
private val InsidePill = 6.dp

/** The chat screen drawn with the pen thread: a long reply, a send that failed, the dark phone composer. */
class ChatContentTest {
    @get:Rule val rule = createComposeRule()

    private fun message(id: String, role: String, text: String, at: Long, status: String = MESSAGE_STATUS_SENT) =
        Message(id, "s1", role, if (role == "user") null else "chitchat", if (role == "user") null else "Nomi", text, null, at, status)

    private fun chat(vararg messages: Message) = ChatState(messages = messages.toList(), draft = null, activeAgent = null)

    private fun show(state: ChatState, dark: Boolean = false, phone: Boolean = false, onRetry: (String) -> Unit = {}) {
        rule.setContent {
            NomiTheme(dark = dark, reducedMotion = true, coarsePointer = phone) {
                Box(Modifier.size(if (phone) PhoneWidth else DeskWidth, if (phone) PhoneHeight else DeskHeight)) {
                    Screen(state, onRetry)
                }
            }
        }
    }

    @Composable
    private fun Screen(state: ChatState, onRetry: (String) -> Unit) =
        ChatContent("Saturday plan", state, ChatComposerState(), {}, {}, {}, onBack = {}, timeZone = TimeZone.UTC, onRetrySend = onRetry)

    @Test
    fun longReplyKeepsReplyBarReachable() {
        val long = (1..PARAGRAPHS).joinToString("\n\n") { "Paragraph $it of the market plan, with the stalls in order." }
        show(chat(message("u1", "user", "Plan my Saturday", 1), message("r1", "assistant", long, 2)))

        rule.onNode(hasScrollToNodeAction()).performScrollToNode(hasContentDescription("Good reply"))
        rule.onNode(hasContentDescription("Good reply")).assertIsDisplayed()
    }

    @Test
    fun failedSendRetriesOnce() {
        val retried = mutableListOf<String>()
        show(chat(message("local-a", "user", "Book the 8am train", 1, MESSAGE_STATUS_FAILED)), phone = true, onRetry = { retried += it })

        rule.onNodeWithTag(PHONE_COMPOSER_TAG).assertExists()
        rule.onAllNodesWithText("Book the 8am train").assertCountEquals(1)
        rule.onNodeWithText("Retry").performClick()
        rule.waitForIdle()

        assertEquals(listOf("local-a"), retried)
        rule.onAllNodesWithText("Book the 8am train").assertCountEquals(1)
    }

    @Test
    fun darkPhoneComposerUsesDarkPen() {
        show(chat(message("u1", "user", "Plan my Saturday", 1)), dark = true, phone = true)

        val pill = rule.onNodeWithTag(PHONE_PILL_TAG).fetchSemanticsNode().boundsInRoot
        val field = rule.onNodeWithText("Message Nomi", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val map = rule.onRoot().captureToImage().toPixelMap()
        val x = with(rule.density) { (pill.left + InsidePill.toPx()).toInt() }
        val y = field.center.y.toInt()
        val drawn = map[x, y]
        val expected = Color(NomiPenColors.dark.surface)
        val close = abs(expected.red - drawn.red) <= CHANNEL_TOLERANCE &&
            abs(expected.green - drawn.green) <= CHANNEL_TOLERANCE &&
            abs(expected.blue - drawn.blue) <= CHANNEL_TOLERANCE
        assertTrue(close, "composer fill: expected $expected, drew $drawn")
    }
}

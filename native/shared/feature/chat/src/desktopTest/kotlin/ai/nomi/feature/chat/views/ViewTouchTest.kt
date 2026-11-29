package ai.nomi.feature.chat.views

import ai.nomi.designsystem.generated.NomiPenColors
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import kotlinx.datetime.TimeZone
import org.junit.Rule
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertTrue

private const val CHANNEL_TOLERANCE = 3f / 255f
private val ViewWidth = 390.dp
/** The pen's touch floor. */
private val MinTouch = 44.dp
/** Just inside an option card, short of its 14 padding. */
private val InsideOption = 6.dp

/** The views' choices: the chosen one looks chosen, and every target takes a finger. */
class ViewTouchTest {
    @get:Rule val rule = createComposeRule()

    private val decision = ChatView.Decision(
        "How should we host the app?",
        listOf(
            ChatView.Option("Shipyard", "One click", listOf("Set up already"), emptyList(), recommended = true),
            ChatView.Option("Export the code", "Host it anywhere", emptyList(), listOf("You run the server"), recommended = false),
        ),
    )

    private fun show(view: ChatView, coarse: Boolean = false) {
        rule.setContent {
            NomiTheme(dark = false, reducedMotion = true, coarsePointer = coarse) {
                Box(Modifier.width(ViewWidth)) { ChatViewBlock(view, "Koda", answered = false, onSend = {}, timeZone = TimeZone.UTC) }
            }
        }
    }

    private fun fillBeside(label: String): Color {
        val bounds = rule.onNodeWithText(label, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val map = rule.onRoot().captureToImage().toPixelMap()
        val x = with(rule.density) { (bounds.left - InsideOption.toPx()).toInt() }
        return map[x, bounds.center.y.toInt()]
    }

    private fun close(expected: Color, actual: Color) =
        abs(expected.red - actual.red) <= CHANNEL_TOLERANCE && abs(expected.green - actual.green) <= CHANNEL_TOLERANCE &&
            abs(expected.blue - actual.blue) <= CHANNEL_TOLERANCE

    @Test
    fun theChosenDecisionTakesTheAccentGround() {
        show(decision)
        rule.onNodeWithText("Export the code").performClick()
        rule.waitForIdle()

        val chosen = fillBeside("Export the code")
        val expected = Color(NomiPenColors.light.accentBg).compositeOver(Color(NomiPenColors.light.surface))
        assertTrue(close(expected, chosen), "chosen option: expected $expected, drew $chosen")
        assertTrue(!close(chosen, fillBeside("Shipyard")), "the chosen option looks like the others")
    }

    @Test
    fun choiceChipsTakeAFinger() {
        val form = ChatView.Form(
            "Trip", null,
            listOf(ChatView.FormField("pace", "Pace", ChatView.FieldType.Select, false, listOf("Relaxed"), null, null)),
            null,
        )
        show(form, coarse = true)

        val height = with(rule.density) { rule.onNodeWithText("Relaxed").fetchSemanticsNode().boundsInRoot.height.toDp() }
        assertTrue(height >= MinTouch, "a choice chip is $height tall on a finger")
    }

    @Test
    fun aListLinkTakesAFinger() {
        val list = ChatView.List(
            "Reading", ChatView.ListStyle.Bullet,
            listOf(ChatView.ListItem("The park's trail notes", null, null, null, done = false, url = "https://example.org/trails")),
        )
        show(list, coarse = true)

        val height = with(rule.density) { rule.onNodeWithText("The park's trail notes").fetchSemanticsNode().boundsInRoot.height.toDp() }
        assertTrue(height >= MinTouch, "a list link is $height tall on a finger")
    }
}

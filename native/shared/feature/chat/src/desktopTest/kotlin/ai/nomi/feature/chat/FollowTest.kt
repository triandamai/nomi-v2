package ai.nomi.feature.chat

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

private const val ROWS = 10
private const val LAST = ROWS - 1
private const val PARKED = 5
/** Half a row in: the last row peeks in at the bottom. */
private const val PEEK_PX = 50
private val Viewport = 400.dp
private val RowHeight = 100.dp
private val TallRow = 900.dp

/** Following the thread down to its last row's end, whether that row is on screen, off it, or taller than the screen. */
class FollowTest {
    @get:Rule val rule = createComposeRule()

    private lateinit var list: LazyListState
    private lateinit var scope: CoroutineScope

    private fun show(last: androidx.compose.ui.unit.Dp = RowHeight) {
        rule.setContent {
            list = rememberLazyListState()
            scope = rememberCoroutineScope()
            LazyColumn(Modifier.height(Viewport), state = list) {
                items(ROWS) { i -> Box(Modifier.fillMaxWidth().height(if (i == LAST) last else RowHeight)) }
            }
        }
    }

    private fun follow() {
        rule.runOnIdle { scope.launch { list.followToEnd(LAST) } }
        rule.waitForIdle()
    }

    @Test
    fun aLastRowOnScreenIsFollowedNotScrolledBack() {
        show()
        rule.runOnIdle { scope.launch { list.scrollToItem(PARKED, PEEK_PX) } }
        rule.waitForIdle()
        val before = rule.runOnIdle { list.firstVisibleItemIndex }

        follow()

        rule.runOnIdle {
            assertTrue(list.firstVisibleItemIndex >= before, "scrolled back from row $before to ${list.firstVisibleItemIndex}")
            assertTrue(!list.canScrollForward, "stopped short of the end")
        }
    }

    @Test
    fun aLastRowOffScreenIsFollowedToItsEnd() {
        show(last = TallRow)

        follow()

        rule.runOnIdle {
            assertEquals(LAST, list.firstVisibleItemIndex)
            assertTrue(!list.canScrollForward, "a tall last row ends on its end")
        }
    }
}

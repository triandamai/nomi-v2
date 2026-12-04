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
private const val LATEST = 0
private const val SCROLLED_UP = 5
/** Half a row up from the latest message. */
private const val PEEK_PX = 50
private val Viewport = 400.dp
private val RowHeight = 100.dp
private val TallRow = 900.dp

/** A reverseLayout thread starts at the bottom (index 0) and scrollToLatest returns there from any scroll position. */
class FollowTest {
    @get:Rule val rule = createComposeRule()

    private lateinit var list: LazyListState
    private lateinit var scope: CoroutineScope

    private fun show(latest: androidx.compose.ui.unit.Dp = RowHeight) {
        rule.setContent {
            list = rememberLazyListState()
            scope = rememberCoroutineScope()
            LazyColumn(Modifier.height(Viewport), state = list, reverseLayout = true) {
                items(ROWS) { i -> Box(Modifier.fillMaxWidth().height(if (i == LATEST) latest else RowHeight)) }
            }
        }
    }

    private fun scrollToLatest() {
        rule.runOnIdle { scope.launch { list.scrollToLatest() } }
        rule.waitForIdle()
    }

    @Test
    fun threadStartsAtTheBottomWithoutScrolling() {
        show(latest = TallRow)

        rule.runOnIdle {
            assertEquals(LATEST, list.firstVisibleItemIndex)
            assertEquals(0, list.firstVisibleItemScrollOffset)
            assertTrue(!list.canScrollBackward, "should already be at the bottom")
        }
    }

    @Test
    fun aLatestRowPartiallyScrolledUpReturnsToItsEnd() {
        show()
        rule.runOnIdle { scope.launch { list.scrollToItem(LATEST, PEEK_PX) } }
        rule.waitForIdle()

        scrollToLatest()

        rule.runOnIdle {
            assertEquals(LATEST, list.firstVisibleItemIndex)
            assertEquals(0, list.firstVisibleItemScrollOffset)
            assertTrue(!list.canScrollBackward, "stopped short of the end")
        }
    }

    @Test
    fun aLatestRowOffScreenReturnsToItsEnd() {
        show(latest = TallRow)
        rule.runOnIdle { scope.launch { list.scrollToItem(SCROLLED_UP) } }
        rule.waitForIdle()

        scrollToLatest()

        rule.runOnIdle {
            assertEquals(LATEST, list.firstVisibleItemIndex)
            assertEquals(0, list.firstVisibleItemScrollOffset)
            assertTrue(!list.canScrollBackward, "a tall latest row ends on its end")
        }
    }
}

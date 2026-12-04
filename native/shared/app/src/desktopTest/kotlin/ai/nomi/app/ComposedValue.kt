package ai.nomi.app

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest

/** Runs [block] inside a composition, for tests of helpers that read localized strings with `stringResource`. */
@OptIn(ExperimentalTestApi::class)
fun <T> composed(block: @Composable () -> T): T {
    // A failed assertion inside the block throws out of the composition, and so out of the test.
    val result = ArrayList<T>(1)
    runComposeUiTest {
        setContent { result.add(block()) }
        waitForIdle()
    }
    return result.first()
}

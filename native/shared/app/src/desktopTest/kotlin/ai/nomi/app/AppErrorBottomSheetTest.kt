package ai.nomi.app

import ai.nomi.core.AppError
import ai.nomi.designsystem.ds.APP_ERROR_SHEET_TAG
import ai.nomi.designsystem.ds.AppErrorSheetBody
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

class AppErrorBottomSheetTest {
    @get:Rule val rule = createComposeRule()

    @Test
    fun clockSkewSheetShowsGuidanceExpandsDetailsAndInvokesCallbacks() {
        var retried = 0
        var dismissed = 0
        val error = AppError.DeviceClockSkew(
            technicalDetails = "NomiException.Network: certificate not valid yet (verification time 1792375050)",
        )

        rule.setContent {
            NomiTheme(reducedMotion = true) {
                AppErrorSheetBody(
                    error = error,
                    onDismiss = { dismissed++ },
                    onRetry = { retried++ },
                )
            }
        }

        rule.onNodeWithTag(APP_ERROR_SHEET_TAG).assertIsDisplayed()
        rule.onNodeWithText(error.message).assertIsDisplayed()
        rule.onNodeWithText("WHAT YOU CAN DO").assertIsDisplayed()
        rule.onNodeWithText(error.hint).assertIsDisplayed()
        rule.onNodeWithText("1792375050", substring = true).assertDoesNotExist()

        rule.onNodeWithText("Show technical details").performClick()
        rule.onNodeWithText("1792375050", substring = true).assertIsDisplayed()
        rule.onNodeWithText("Hide technical details").assertIsDisplayed()

        rule.onNodeWithText("Try again").performClick()
        assertEquals(1, retried)
        assertEquals(0, dismissed)
    }

    @Test
    fun nonRetryableSheetHidesTryAgainButton() {
        var dismissed = 0
        val error = AppError.SessionEnded()

        rule.setContent {
            NomiTheme(reducedMotion = true) {
                AppErrorSheetBody(
                    error = error,
                    onDismiss = { dismissed++ },
                    onRetry = null,
                )
            }
        }

        rule.onNodeWithText(error.message).assertIsDisplayed()
        rule.onNodeWithText("Try again").assertDoesNotExist()
        rule.onNodeWithText("Dismiss").performClick()
        assertEquals(1, dismissed)
    }

    @Test
    fun realtimeDisconnectedSheetAsksUserToReopenApp() {
        var dismissed = 0
        val error = AppError.RealtimeDisconnected(attempts = 10)

        rule.setContent {
            NomiTheme(reducedMotion = true) {
                AppErrorSheetBody(
                    error = error,
                    onDismiss = { dismissed++ },
                    onRetry = null,
                )
            }
        }

        rule.onNodeWithText("Couldn't reconnect to Nomi's live updates after 10 attempts.").assertIsDisplayed()
        rule.onNodeWithText("reopen the app", substring = true).assertIsDisplayed()
        rule.onNodeWithText("Try again").assertDoesNotExist()
        rule.onNodeWithText("Dismiss").performClick()
        assertEquals(1, dismissed)
    }
}

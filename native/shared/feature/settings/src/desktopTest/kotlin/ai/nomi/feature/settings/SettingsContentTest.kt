package ai.nomi.feature.settings

import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.ProfileDto
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Rule
import kotlin.test.Test

class SettingsContentTest {
    @get:Rule val rule = createComposeRule()

    @Test
    fun generalSettingsHaveNoHomeLayoutNavDrawerOrPinnedFeatures() {
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                SettingsContent(profile = ProfileDto("Budi Santoso", null, "budi@nomi.test"), onSignOut = {})
            }
        }

        rule.onNodeWithText("Home layout").assertDoesNotExist()
        rule.onNodeWithText("Navigation drawer").assertDoesNotExist()
        rule.onNodeWithText("Pinned features").assertDoesNotExist()
        rule.onNodeWithText("Pinned").assertDoesNotExist()

        rule.onNodeWithText("Appearance").assertExists()
        rule.onNodeWithText("Companion").assertExists()
        rule.onNodeWithText("Integrations").assertExists()
        rule.onNodeWithText("About").assertExists()
    }
}

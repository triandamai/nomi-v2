package ai.nomi.feature.settings

import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.ProfileDto
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Rule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlin.test.Test
import kotlin.test.assertEquals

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

    @Test
    fun timeZoneRowIsPresentAndChoosingOneSavesIt() {
        var saved by mutableStateOf("UTC")
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                SettingsContent(
                    profile = ProfileDto("Budi Santoso", null, "budi@nomi.test"),
                    onSignOut = {},
                    timezone = saved,
                    onSelectTimezone = { saved = it },
                )
            }
        }

        rule.onNodeWithText("Time zone").assertExists()
        rule.onNodeWithText("Used for reminders and your activity.").assertExists()
        rule.onNodeWithContentDescription("Choose your time zone").performClick()
        rule.onNodeWithText("Asia/Jakarta").performClick()
        assertEquals("Asia/Jakarta", saved)
    }

    @Test
    fun companionSoundsCanBeTurnedOff() {
        var sounds by mutableStateOf(true)
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                SettingsContent(
                    profile = ProfileDto("Budi Santoso", null, "budi@nomi.test"),
                    onSignOut = {},
                    soundsEnabled = sounds,
                    onSoundsEnabledChange = { sounds = it },
                )
            }
        }

        rule.onNodeWithText("Sounds").assertExists()
        rule.onNodeWithText("A short sound as the companion opens, closes and moves").performScrollTo().performClick()
        assertEquals(false, sounds)
    }

    @Test
    fun languageCanBeChanged() {
        var language by mutableStateOf(LANGUAGE_EN)
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                SettingsContent(
                    profile = ProfileDto("Budi Santoso", null, "budi@nomi.test"),
                    onSignOut = {},
                    language = language,
                    onSelectLanguage = { language = it },
                )
            }
        }

        rule.onNodeWithText("Bahasa Indonesia").performScrollTo().performClick()
        assertEquals(LANGUAGE_ID, language)
    }
}

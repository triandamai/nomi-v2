package ai.nomi.app.screens

import ai.nomi.feature.chat.NewChatContent
import androidx.compose.ui.test.junit4.createComposeRule
import org.junit.Rule
import kotlin.test.Test

/** The blank chat on a phone and a laptop, light and dark (`routes/(app)/chat/new`). */
class NewChatScreenshotTest {
    @get:Rule val rule = createComposeRule()

    private fun capture(device: Device, dark: Boolean) = rule.captureScreen("new_chat", device, dark) {
        NewChatContent(draft = "", busy = false, error = null, onDraftChange = {}, onSend = {}, onStarter = {}, onBack = {})
    }

    @Test fun phoneLight() = capture(Device.Phone, false)
    @Test fun phoneDark() = capture(Device.Phone, true)
    @Test fun wideLight() = capture(Device.Wide, false)
    @Test fun wideDark() = capture(Device.Wide, true)
}

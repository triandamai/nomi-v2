package ai.nomi.app

import java.nio.file.Files
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class FileDeviceSettingsTest {
    @Test
    fun aSavedSwitchIsReadBackByTheNextLaunch() {
        val dir = Files.createTempDirectory("nomi-settings").toFile()
        FileDeviceSettings(dir).putBoolean("companion.sounds", false)

        val next = FileDeviceSettings(dir)
        assertEquals(false, next.getBoolean("companion.sounds"))
        assertNull(next.getBoolean("companion.island"))
    }

    @Test
    fun anUnreadableFileReadsAsNothingSaved() {
        val dir = Files.createTempDirectory("nomi-settings").toFile()
        dir.resolve(DEVICE_SETTINGS_FILE).writeText("\u0000not properties\\u12")
        assertNull(FileDeviceSettings(dir).getBoolean("companion.sounds"))
    }
}

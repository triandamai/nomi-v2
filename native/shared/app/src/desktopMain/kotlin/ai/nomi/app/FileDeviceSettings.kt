package ai.nomi.app

import ai.nomi.data.DeviceSettings
import java.io.File
import java.util.Properties

internal const val DEVICE_SETTINGS_FILE = "settings.properties"

/** Device settings in a properties file in the app's data folder; a missing or unreadable file reads as empty. */
class FileDeviceSettings(dataDir: File) : DeviceSettings {
    private val file = dataDir.resolve(DEVICE_SETTINGS_FILE)
    private val values = Properties().apply {
        runCatching { if (file.exists()) file.inputStream().use { load(it) } }.onFailure { clear() }
    }

    @Synchronized
    override fun getBoolean(key: String): Boolean? = values.getProperty(key)?.toBooleanStrictOrNull()

    @Synchronized
    override fun putBoolean(key: String, value: Boolean) {
        values.setProperty(key, value.toString())
        runCatching {
            file.parentFile?.mkdirs()
            file.outputStream().use { values.store(it, null) }
        }
    }
}

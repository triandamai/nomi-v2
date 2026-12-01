package ai.nomi.app

import ai.nomi.data.DeviceSettings
import android.content.Context

private const val PREFS_NAME = "nomi_device_settings"

/** Device settings in the app's own SharedPreferences. */
class AndroidDeviceSettings(context: Context) : DeviceSettings {
    private val prefs = context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    override fun getBoolean(key: String): Boolean? = if (prefs.contains(key)) prefs.getBoolean(key, false) else null

    override fun putBoolean(key: String, value: Boolean) {
        prefs.edit().putBoolean(key, value).apply()
    }
}

package ai.nomi.app

import ai.nomi.data.DeviceSettings
import platform.Foundation.NSUserDefaults

/** Device settings in the app's standard user defaults. */
class IosDeviceSettings : DeviceSettings {
    private val defaults = NSUserDefaults.standardUserDefaults

    override fun getBoolean(key: String): Boolean? = if (defaults.objectForKey(key) != null) defaults.boolForKey(key) else null

    override fun putBoolean(key: String, value: Boolean) {
        defaults.setBool(value, forKey = key)
    }
}

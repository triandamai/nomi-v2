package ai.nomi.data

/**
 * Small settings kept on this device only (not the account's preferences on the server), such as which companion
 * surfaces show here. Each platform keeps them in its own store; nothing secret goes in here.
 */
interface DeviceSettings {
    fun getBoolean(key: String): Boolean?
    fun putBoolean(key: String, value: Boolean)
}

/** Settings that last only while the app runs (tests, and before a platform store is wired). */
class InMemoryDeviceSettings : DeviceSettings {
    private val values = mutableMapOf<String, Boolean>()
    override fun getBoolean(key: String): Boolean? = values[key]
    override fun putBoolean(key: String, value: Boolean) {
        values[key] = value
    }
}

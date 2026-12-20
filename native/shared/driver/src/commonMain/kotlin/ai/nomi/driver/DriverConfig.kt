package ai.nomi.driver

import kotlinx.serialization.Serializable

@Serializable
data class DriverConfig(
    val baseUrl: String,
    val dataDir: String,
    val logLevel: String = "info",
    val eventBufferCapacity: Int = 256,
)

@Serializable
data class DeviceDescriptor(
    val platform: String,
    val name: String? = null,
    val brand: String? = null,
    val model: String? = null,
    val osName: String? = null,
    val osVersion: String? = null,
    val appVersion: String,
)

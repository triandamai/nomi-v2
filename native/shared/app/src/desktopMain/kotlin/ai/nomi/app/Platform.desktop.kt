package ai.nomi.app

import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.createDesktopChatCoreDriver
import ai.nomi.driver.defaultDesktopDataDir
import ai.nomi.network.ApiConfig
import ai.nomi.network.HOSTED_API_URL
import ai.nomi.network.requireBackendUrl
import androidx.compose.runtime.Composable
import org.koin.core.module.Module
import org.koin.dsl.module
import java.net.InetAddress

const val API_URL_PROPERTY = "nomi.apiUrl"
const val API_URL_ENV = "NOMI_API_URL"
const val DEFAULT_DESKTOP_API_URL = HOSTED_API_URL

private const val SDK_DIR = "sdk"
private val VERSION_PROPERTIES = listOf("jpackage.app-version", "nomi.version")
private const val DEV_VERSION = "dev"
private const val LOCAL_SUFFIX = ".local"

fun desktopApiUrl(): String =
    System.getProperty(API_URL_PROPERTY)?.takeIf { it.isNotBlank() }
        ?: System.getenv(API_URL_ENV)?.takeIf { it.isNotBlank() }
        ?: DEFAULT_DESKTOP_API_URL

@Composable
actual fun rememberReducedMotion(): Boolean = false

@Composable
actual fun rememberShareText(): ((String) -> Unit)? = null

fun desktopPlatformModule(apiUrl: String = desktopApiUrl()): Module {
    requireBackendUrl(apiUrl)
    return module {
        val dataDir = defaultDesktopDataDir()
        single { ApiConfig(apiUrl) }
        single<ai.nomi.data.DeviceSettings> { FileDeviceSettings(dataDir) }
        single { desktopDevice() }
        single<ChatCoreDriver> {
            createDesktopChatCoreDriver(
                baseUrl = get<ApiConfig>().baseUrl,
                dataDir = dataDir.resolve(SDK_DIR).path,
            )
        }
    }
}

private fun desktopDevice(): DeviceDescriptor {
    val os = System.getProperty("os.name").orEmpty()
    val platform = when {
        os.startsWith("Mac", ignoreCase = true) -> "macos"
        os.startsWith("Windows", ignoreCase = true) -> "windows"
        else -> "linux"
    }
    val host = runCatching { InetAddress.getLocalHost().hostName.removeSuffix(LOCAL_SUFFIX) }.getOrNull()?.takeIf { it.isNotBlank() }
    return DeviceDescriptor(
        platform = platform,
        name = host ?: os,
        brand = if (platform == "macos") "Apple" else null,
        model = System.getProperty("os.arch"),
        osName = os.takeIf { it.isNotBlank() },
        osVersion = System.getProperty("os.version"),
        appVersion = VERSION_PROPERTIES.firstNotNullOfOrNull { System.getProperty(it)?.takeIf(String::isNotBlank) } ?: DEV_VERSION,
    )
}

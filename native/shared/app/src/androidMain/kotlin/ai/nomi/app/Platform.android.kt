package ai.nomi.app

import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.createAndroidChatCoreDriver
import ai.nomi.network.ApiConfig
import ai.nomi.network.requireBackendUrl
import android.content.Context
import android.content.Intent
import android.os.Build
import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import org.koin.android.ext.koin.androidContext
import org.koin.core.module.Module
import org.koin.dsl.module

private const val SDK_DIR = "nomi-sdk"
private const val ANIMATIONS_OFF = 0f
private const val DEFAULT_ANIMATOR_SCALE = 1f
private const val TEXT_PLAIN = "text/plain"
private const val PLATFORM_ANDROID = "android"
private const val OS_ANDROID = "Android"
private const val UNKNOWN_VERSION = "unknown"

@Composable
actual fun rememberReducedMotion(): Boolean {
    val resolver = LocalContext.current.contentResolver
    return remember(resolver) {
        Settings.Global.getFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, DEFAULT_ANIMATOR_SCALE) == ANIMATIONS_OFF
    }
}

@Composable
actual fun rememberShareText(): ((String) -> Unit)? {
    val context = LocalContext.current
    return remember(context) {
        { text ->
            val send = Intent(Intent.ACTION_SEND).setType(TEXT_PLAIN).putExtra(Intent.EXTRA_TEXT, text)
            context.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        }
    }
}

fun androidPlatformModule(apiUrl: String): Module = module {
    single { ApiConfig(requireBackendUrl(apiUrl)) }
    single<ai.nomi.data.DeviceSettings> { AndroidDeviceSettings(androidContext()) }
    single { androidDevice(androidContext()) }
    single<ChatCoreDriver> {
        val ctx = androidContext()
        createAndroidChatCoreDriver(
            context = ctx,
            baseUrl = get<ApiConfig>().baseUrl,
            dataDir = ctx.filesDir.resolve(SDK_DIR).path,
        )
    }
}

private fun androidDevice(context: Context): DeviceDescriptor {
    val version = runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrNull()
    val brand = Build.BRAND.takeIf { it.isNotBlank() }
    val model = Build.MODEL.takeIf { it.isNotBlank() }
    val name = model?.let { if (brand == null || it.startsWith(brand, ignoreCase = true)) it else "${brand.replaceFirstChar(Char::uppercase)} $it" }
    return DeviceDescriptor(
        platform = PLATFORM_ANDROID,
        name = name,
        brand = brand,
        model = model,
        osName = OS_ANDROID,
        osVersion = Build.VERSION.RELEASE,
        appVersion = version ?: UNKNOWN_VERSION,
    )
}

package ai.nomi.app

import ai.nomi.app.di.initKoin
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.createIosChatCoreDriver
import ai.nomi.network.ApiConfig
import ai.nomi.network.HOSTED_API_URL
import ai.nomi.network.requireBackendUrl
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.window.ComposeUIViewController
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.alloc
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.ptr
import kotlinx.cinterop.toKString
import org.koin.core.module.Module
import org.koin.dsl.module
import org.koin.mp.KoinPlatformTools
import platform.Foundation.NSBundle
import platform.Foundation.NSLog
import platform.UIKit.UIAccessibilityIsReduceMotionEnabled
import platform.UIKit.UIDevice
import platform.UIKit.UIViewController
import platform.posix.uname
import platform.posix.utsname
import kotlin.concurrent.atomics.AtomicBoolean
import kotlin.concurrent.atomics.ExperimentalAtomicApi
import kotlin.experimental.ExperimentalNativeApi
import kotlin.native.setUnhandledExceptionHook
import kotlin.native.terminateWithUnhandledException

private const val API_URL_PLIST_KEY = "NomiApiUrl"
private const val PLATFORM_IOS = "ios"
private const val BRAND_APPLE = "Apple"
private const val VERSION_PLIST_KEY = "CFBundleShortVersionString"
private const val UNKNOWN_VERSION = "unknown"
private const val IOS_UI_SCALE = 1.08f
private const val IOS_FONT_SCALE = 1.04f

@OptIn(ExperimentalAtomicApi::class)
private val koinStarted = AtomicBoolean(false)

@Composable
actual fun rememberReducedMotion(): Boolean = remember { UIAccessibilityIsReduceMotionEnabled() }

@Composable
actual fun rememberShareText(): ((String) -> Unit)? = null

fun iosPlatformModule(): Module = module {
    val apiUrl = (NSBundle.mainBundle.objectForInfoDictionaryKey(API_URL_PLIST_KEY) as? String)?.takeIf { it.isNotBlank() } ?: HOSTED_API_URL
    single { ApiConfig(requireBackendUrl(apiUrl)) }
    single<ai.nomi.data.DeviceSettings> { IosDeviceSettings() }
    single { iosDevice() }
    single<ChatCoreDriver> {
        createIosChatCoreDriver(baseUrl = get<ApiConfig>().baseUrl)
    }
}

private fun iosDevice(): DeviceDescriptor {
    val device = UIDevice.currentDevice
    return DeviceDescriptor(
        platform = PLATFORM_IOS,
        name = device.model,
        brand = BRAND_APPLE,
        model = machineId() ?: device.model,
        osName = device.systemName,
        osVersion = device.systemVersion,
        appVersion = NSBundle.mainBundle.objectForInfoDictionaryKey(VERSION_PLIST_KEY) as? String ?: UNKNOWN_VERSION,
    )
}

@OptIn(ExperimentalForeignApi::class)
private fun machineId(): String? = memScoped {
    val info = alloc<utsname>()
    if (uname(info.ptr) != 0) return@memScoped null
    info.machine.toKString().takeIf { it.isNotBlank() }
}

@OptIn(ExperimentalNativeApi::class)
private fun logCrashes() {
    setUnhandledExceptionHook { failure ->
        NSLog("Nomi crashed: %@", failure.stackTraceToString())
        terminateWithUnhandledException(failure)
    }
}

@OptIn(ExperimentalAtomicApi::class)
fun MainViewController(): UIViewController {
    if (koinStarted.compareAndSet(false, true)) {
        logCrashes()
        initKoin(iosPlatformModule())
    }
    return ComposeUIViewController {
        val base = LocalDensity.current
        CompositionLocalProvider(
            LocalDensity provides Density(
                density = base.density * IOS_UI_SCALE,
                fontScale = base.fontScale * IOS_FONT_SCALE,
            ),
        ) {
            NomiApp()
        }
    }
}

fun setAppForeground(foreground: Boolean) {
    KoinPlatformTools.defaultContext().getOrNull()?.getOrNull<ChatCoreDriver>()?.setAppForeground(foreground)
}

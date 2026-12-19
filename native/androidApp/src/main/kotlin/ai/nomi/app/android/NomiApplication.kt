package ai.nomi.app.android

import ai.nomi.app.androidPlatformModule
import ai.nomi.app.di.AppScope
import ai.nomi.app.di.initKoin
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import android.app.Application
import android.net.ConnectivityManager
import android.net.Network
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import org.koin.android.ext.koin.androidContext
import org.koin.dsl.module

class NomiApplication : Application() {
    private var networkCallback: ConnectivityManager.NetworkCallback? = null

    override fun onCreate() {
        super.onCreate()
        val overlayModule = module {
            single(createdAtStart = true) {
                BubbleOverlayController(
                    context = this@NomiApplication,
                    scope = get(AppScope),
                    appState = get(),
                    companion = get(),
                )
            }
        }
        val koin = initKoin(androidPlatformModule(BuildConfig.NOMI_API_URL)) {
            androidContext(this@NomiApplication)
            modules(overlayModule)
        }.koin

        val driver = koin.get<ChatCoreDriver>()
        val appScope = koin.get<CoroutineScope>(AppScope)
        val cm = getSystemService(ConnectivityManager::class.java)
        if (cm != null) {
            val callback = object : ConnectivityManager.NetworkCallback() {
                override fun onAvailable(network: Network) {
                    appScope.launch { runCatching { driver.execute(CoreCommand.SetNetworkAvailable(true)) } }
                }

                override fun onLost(network: Network) {
                    appScope.launch { runCatching { driver.execute(CoreCommand.SetNetworkAvailable(false)) } }
                }
            }
            networkCallback = callback
            runCatching { cm.registerDefaultNetworkCallback(callback) }
        }
    }
}

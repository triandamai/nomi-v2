package ai.nomi.app.di

import ai.nomi.app.screens.connections.ConnectionsViewModel
import ai.nomi.app.screens.memory.MemoryViewModel
import ai.nomi.app.screens.models.ModelsViewModel
import ai.nomi.app.screens.money.MoneyViewModel
import ai.nomi.app.screens.plan.PlanViewModel
import ai.nomi.app.screens.profile.ProfileViewModel
import ai.nomi.app.screens.projects.ProjectToolsViewModel
import ai.nomi.app.screens.projects.ProjectWorkspaceViewModel
import ai.nomi.app.screens.projects.ProjectsViewModel
import ai.nomi.app.screens.reminders.RemindersViewModel
import ai.nomi.companion.CompanionController
import ai.nomi.companion.platformSoundPlayer
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppStateStore
import ai.nomi.data.AttachmentPreviews
import ai.nomi.data.CompanionPreferences
import ai.nomi.data.DeviceSettings
import ai.nomi.data.InMemoryDeviceSettings
import ai.nomi.feature.auth.SignInViewModel
import ai.nomi.feature.chat.ChatViewModel
import ai.nomi.feature.chat.NewChatViewModel
import ai.nomi.feature.chats.ChatsViewModel
import ai.nomi.feature.home.HomeViewModel
import ai.nomi.feature.notifications.NotificationsViewModel
import ai.nomi.feature.settings.SettingsViewModel
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import org.koin.core.KoinApplication
import org.koin.core.context.startKoin
import org.koin.core.module.Module
import org.koin.core.module.dsl.viewModel
import org.koin.core.qualifier.named
import org.koin.dsl.module
import org.koin.dsl.onClose
import kotlin.time.Clock

val AppScope = named("app")

private const val LOG_PREFIX = "Nomi: "

internal fun appLog(message: String) = println(LOG_PREFIX + message)

private val backgroundFailures = CoroutineExceptionHandler { _, failure ->
    appLog("background work failed: ${failure.stackTraceToString()}")
}

val coreModule: Module = module {
    single<CoroutineScope>(AppScope) {
        CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate + backgroundFailures)
    } onClose { it?.cancel() }
    single { CompanionPreferences(getOrNull<DeviceSettings>() ?: InMemoryDeviceSettings()) }
    single { AppStateStore(scope = get(AppScope), driver = get(), device = get(), log = ::appLog) }
    single { AttachmentPreviews(driver = get(), log = ::appLog) }
    single {
        CompanionController(
            scope = get(AppScope),
            driver = get(),
            appState = get(),
            preferences = get(),
            log = ::appLog,
            soundPlayer = platformSoundPlayer(),
        )
    }
    single { AppErrorCenter() }
}

val featureModule: Module = module {
    viewModel { SignInViewModel(driver = get()) }
    viewModel { HomeViewModel(driver = get(), appState = get(), log = ::appLog, errorCenter = get()) }
    viewModel { NewChatViewModel(driver = get(), log = ::appLog, errorCenter = get()) }
    viewModel { ChatsViewModel(driver = get(), log = ::appLog, errorCenter = get()) }
    viewModel { (sessionId: String) ->
        ChatViewModel(sessionId = sessionId, driver = get(), apiConfig = get(), log = ::appLog, errorCenter = get())
    }
    viewModel { NotificationsViewModel(driver = get(), log = ::appLog, errorCenter = get()) }
    viewModel { SettingsViewModel(driver = get(), appState = get(), companionPreferences = get(), log = ::appLog) }
    viewModel { MoneyViewModel(driver = get(), errorCenter = get()) }
    viewModel { RemindersViewModel(driver = get(), errorCenter = get()) }
    viewModel { MemoryViewModel(driver = get(), errorCenter = get()) }
    viewModel {
        ProfileViewModel(
            driver = get(),
            appState = get(),
            clock = getOrNull<Clock>() ?: Clock.System,
            errorCenter = get(),
        )
    }
    viewModel { ModelsViewModel(driver = get(), errorCenter = get()) }
    viewModel { PlanViewModel(driver = get(), errorCenter = get()) }
    viewModel { ConnectionsViewModel(driver = get(), errorCenter = get()) }
    viewModel { ProjectsViewModel(driver = get(), errorCenter = get()) }
    viewModel { (sessionId: String) ->
        ProjectWorkspaceViewModel(sessionId = sessionId, driver = get(), log = ::appLog, errorCenter = get())
    }
    viewModel { (projectId: String, name: String, relay: Boolean) ->
        ProjectToolsViewModel(projectId = projectId, projectName = name, relay = relay, driver = get(), log = ::appLog, errorCenter = get())
    }
}

fun appModules(platformModule: Module): List<Module> = listOf(platformModule, coreModule, featureModule)

fun initKoin(platformModule: Module, configure: KoinApplication.() -> Unit = {}): KoinApplication = startKoin {
    configure()
    modules(appModules(platformModule))
}

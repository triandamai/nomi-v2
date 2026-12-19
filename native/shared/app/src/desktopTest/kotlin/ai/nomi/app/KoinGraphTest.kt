package ai.nomi.app

import ai.nomi.app.di.appModules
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
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppStateStore
import ai.nomi.data.AttachmentPreviews
import ai.nomi.data.CompanionPreferences
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.feature.auth.SignInViewModel
import ai.nomi.feature.chat.ChatViewModel
import ai.nomi.feature.chat.NewChatViewModel
import ai.nomi.feature.chats.ChatsViewModel
import ai.nomi.feature.home.HomeViewModel
import ai.nomi.feature.notifications.NotificationsViewModel
import ai.nomi.feature.settings.SettingsViewModel
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import org.koin.core.parameter.parametersOf
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertSame

class KoinGraphTest {
    @AfterTest
    fun tearDown() = stopKoin()

    @Test
    fun every_definition_resolves() {
        val koin = startKoin { modules(appModules(testPlatformModule())) }.koin

        koin.get<ChatCoreDriver>()
        koin.get<AppStateStore>()
        koin.get<CompanionPreferences>()
        koin.get<AttachmentPreviews>()
        koin.get<CompanionController>()
        koin.get<AppErrorCenter>()

        koin.get<SignInViewModel>()
        koin.get<HomeViewModel>()
        koin.get<NewChatViewModel>()
        koin.get<ChatsViewModel>()
        koin.get<ChatViewModel> { parametersOf("s1") }
        koin.get<NotificationsViewModel>()
        koin.get<SettingsViewModel>()
        koin.get<MoneyViewModel>()
        koin.get<RemindersViewModel>()
        koin.get<MemoryViewModel>()
        koin.get<ProfileViewModel>()
        koin.get<ModelsViewModel>()
        koin.get<PlanViewModel>()
        koin.get<ConnectionsViewModel>()
        koin.get<ProjectsViewModel>()
        koin.get<ProjectWorkspaceViewModel> { parametersOf("s1") }
        koin.get<ProjectToolsViewModel> { parametersOf("p1", "Demo", false) }
    }

    @Test
    fun app_wide_objects_are_single_instances() {
        val koin = startKoin { modules(appModules(testPlatformModule())) }.koin

        assertSame(koin.get<ChatCoreDriver>(), koin.get<ChatCoreDriver>())
        assertSame(koin.get<AppStateStore>(), koin.get<AppStateStore>())
        assertSame(koin.get<CompanionController>(), koin.get<CompanionController>())
        assertSame(koin.get<AppErrorCenter>(), koin.get<AppErrorCenter>())
    }
}

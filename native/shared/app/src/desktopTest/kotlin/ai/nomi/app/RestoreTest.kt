package ai.nomi.app

import ai.nomi.app.di.appModules
import ai.nomi.data.AppStateStore
import ai.nomi.driver.CoreError
import ai.nomi.driver.FakeChatCoreDriver
import kotlinx.coroutines.runBlocking
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class RestoreTest {
    @AfterTest
    fun tearDown() = stopKoin()

    @Test
    fun unreadable_token_store_falls_back_to_sign_in() {
        val driver = FakeChatCoreDriver()
        driver.failNextCommand(CoreError.DatabaseError(userMessage = "token store unreadable"))
        val koin = startKoin {
            modules(appModules(testPlatformModule(driver)))
        }.koin
        val appState = koin.get<AppStateStore>()

        runBlocking { appState.bootstrap() }

        assertTrue(appState.restored.value)
        assertFalse(appState.signedIn.value)
    }
}

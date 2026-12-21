package ai.nomi.feature.settings

import ai.nomi.data.AppStateStore
import ai.nomi.data.CompanionPreferences
import ai.nomi.data.InMemoryDeviceSettings
import ai.nomi.data.THEME_DARK
import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ApplicationSnapshot
import ai.nomi.driver.AuthFlowSnapshot
import ai.nomi.driver.AuthStep
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreError
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class SettingsViewModelTest {
    private val mainDispatcher = StandardTestDispatcher()
    private val device = DeviceDescriptor(platform = "linux", name = "Test", appVersion = "1.0.0")

    @BeforeTest
    fun setUp() {
        Dispatchers.setMain(mainDispatcher)
    }

    @AfterTest
    fun tearDown() {
        Dispatchers.resetMain()
    }

    private fun configuredDriver(): FakeChatCoreDriver = FakeChatCoreDriver().apply {
        setSnapshotProvider { query, seq ->
            when (query) {
                SnapshotQuery.Application -> SnapshotData.Application(
                    ApplicationSnapshot(
                        account = AccountSnapshot(
                            userId = "u-1",
                            email = "budi@nomi.test",
                            displayName = "Budi Santoso",
                            preferences = buildJsonObject {
                                put("theme", THEME_DARK)
                                put("timezone", "Asia/Jakarta")
                                put("language", LANGUAGE_ID)
                            },
                        ),
                        authFlow = AuthFlowSnapshot(step = AuthStep.SignedIn),
                        latestSeq = seq,
                    ),
                )
                else -> SnapshotData.Application(ApplicationSnapshot())
            }
        }
    }

    @Test
    fun initRefreshesAccountAndExposesStateFromAppState() = runTest(mainDispatcher) {
        val driver = configuredDriver()
        val appScope = TestScope(UnconfinedTestDispatcher(testScheduler))
        val appState = AppStateStore(appScope, driver, device)
        appState.bootstrap()
        appScope.advanceUntilIdle()
        driver.clearRecordedCommands()

        val vm = SettingsViewModel(driver = driver, appState = appState)
        advanceUntilIdle()

        assertEquals("Budi Santoso", vm.profile.value?.displayName)
        assertEquals(THEME_DARK, vm.theme.value)
        assertEquals("Asia/Jakarta", vm.timezone.value)
        assertEquals(LANGUAGE_ID, vm.language.value)
        assertTrue(driver.executedCommands.any { it == CoreCommand.Refresh(SyncScope.Profile) })
    }

    @Test
    fun preferenceSelectionsDispatchUpdatePreferencesCommands() = runTest(mainDispatcher) {
        val driver = configuredDriver()
        val appScope = TestScope(UnconfinedTestDispatcher(testScheduler))
        val appState = AppStateStore(appScope, driver, device)
        val vm = SettingsViewModel(driver = driver, appState = appState)
        advanceUntilIdle()
        driver.clearRecordedCommands()

        vm.selectTheme("light")
        vm.selectTimezone("Asia/Tokyo")
        vm.selectLanguage(LANGUAGE_ID)
        advanceUntilIdle()

        val patches = driver.executedCommands.filterIsInstance<CoreCommand.UpdatePreferences>().map { it.patch }
        assertEquals(3, patches.size)
        assertTrue(patches.any { it["theme"] == JsonPrimitive("light") })
        assertTrue(patches.any { it["timezone"] == JsonPrimitive("Asia/Tokyo") })
        assertTrue(patches.any { it["language"] == JsonPrimitive(LANGUAGE_ID) })
    }

    @Test
    fun companionTogglesAndSignOutDelegateProperly() = runTest(mainDispatcher) {
        val driver = configuredDriver()
        val appScope = TestScope(UnconfinedTestDispatcher(testScheduler))
        val appState = AppStateStore(appScope, driver, device)
        val prefs = CompanionPreferences(InMemoryDeviceSettings())
        val vm = SettingsViewModel(driver = driver, appState = appState, companionPreferences = prefs)
        advanceUntilIdle()
        driver.clearRecordedCommands()

        vm.setIslandEnabled(false)
        vm.setBubbleEnabled(false)
        vm.setSoundsEnabled(false)
        assertFalse(vm.islandEnabled.value)
        assertFalse(vm.bubbleEnabled.value)
        assertFalse(vm.soundsEnabled.value)
        assertFalse(prefs.islandEnabled.value)
        assertFalse(prefs.bubbleEnabled.value)
        assertFalse(prefs.soundsEnabled.value)

        vm.signOut()
        appScope.advanceUntilIdle()
        assertTrue(driver.executedCommands.any { it is CoreCommand.Logout })
    }

    @Test
    fun failedPreferenceUpdateLogsErrorWithoutThrowing() = runTest(mainDispatcher) {
        val driver = configuredDriver()
        val appScope = TestScope(UnconfinedTestDispatcher(testScheduler))
        val appState = AppStateStore(appScope, driver, device)
        val logs = mutableListOf<String>()
        val vm = SettingsViewModel(driver = driver, appState = appState, log = { logs += it })
        advanceUntilIdle()

        driver.failNextCommand(CoreError.NetworkError(kind = ai.nomi.driver.NetworkErrorKind.Offline, userMessage = "Offline"))
        vm.selectTheme("dark")
        advanceUntilIdle()

        assertTrue(logs.any { it.contains("update theme") })
    }
}

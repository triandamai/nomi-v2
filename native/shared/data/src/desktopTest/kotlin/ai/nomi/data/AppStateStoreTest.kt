package ai.nomi.data

import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ApplicationSnapshot
import ai.nomi.driver.AuthFlowSnapshot
import ai.nomi.driver.AuthStep
import ai.nomi.driver.ConnectionStatus
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreError
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class AppStateStoreTest {
    private val device = DeviceDescriptor(platform = "linux", name = "Test", appVersion = "1.0.0")

    @Test
    fun bootstrapRegistersDeviceRestoresSessionAndProjectsSignedInState() = runTest {
        val driver = FakeChatCoreDriver()
        driver.setSnapshotProvider { query, seq ->
            when (query) {
                SnapshotQuery.Application -> SnapshotData.Application(
                    ApplicationSnapshot(
                        account = AccountSnapshot(userId = "u-1", email = "ana@nomi.test", displayName = "Ana"),
                        authFlow = AuthFlowSnapshot(step = AuthStep.SignedIn),
                        latestSeq = seq,
                    ),
                )
                else -> SnapshotData.Application(ApplicationSnapshot())
            }
        }
        val appScope = TestScope(UnconfinedTestDispatcher(testScheduler))
        val store = AppStateStore(appScope, driver, device)

        store.bootstrap()
        appScope.advanceUntilIdle()

        assertTrue(driver.started)
        assertTrue(store.restored.value)
        assertTrue(store.signedIn.value)
        assertEquals("ana@nomi.test", store.profile.value?.email)
        assertTrue(driver.executedCommands.any { it is CoreCommand.RegisterDevice })
        assertTrue(driver.executedCommands.any { it is CoreCommand.RestoreSession })

        driver.emitLive(LiveNotification.ConnectionChanged(ConnectionStatus.Reconnecting, attempt = 2, lastError = "dropped"))
        appScope.advanceUntilIdle()
        assertEquals(ConnectionStatus.Reconnecting, store.connection.value.status)
        assertEquals(2, store.connection.value.reconnectAttempt)

        store.signOut()
        appScope.advanceUntilIdle()
        assertTrue(driver.executedCommands.any { it is CoreCommand.Logout })
    }

    @Test
    fun bootstrapFailureSettlesRestoredAndSignedOut() = runTest {
        val driver = FakeChatCoreDriver()
        driver.failNextCommand(CoreError.DatabaseError(userMessage = "Keystore locked"))
        val appScope = TestScope(UnconfinedTestDispatcher(testScheduler))
        val store = AppStateStore(appScope, driver, device)

        store.bootstrap()
        appScope.advanceUntilIdle()

        assertTrue(store.restored.value)
        assertFalse(store.signedIn.value)

        driver.emitEvent(DomainEventType.UserLoggedOut, DomainEvent.UserLoggedOut(ai.nomi.driver.SignOutReason.UserRequested))
        appScope.advanceUntilIdle()
        assertFalse(store.signedIn.value)
    }
}

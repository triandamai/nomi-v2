package ai.nomi.driver

import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import java.nio.file.Files
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue
import kotlin.time.measureTime

class UniffiChatCoreDriverIntegrationTest {
    @Test
    fun realRustEngineStartsValidatesFansOutEventsAndShutsDownQuickly() = runBlocking {
        val dir = Files.createTempDirectory("nomi-driver-test").toFile()
        try {
            val driver = createDesktopChatCoreDriver(
                baseUrl = "http://127.0.0.1:9",
                dataDir = dir.absolutePath,
            )
            driver.start()
            assertTrue(driver.deviceId().isNotBlank())
            assertTrue(driver.engineVersion().isNotBlank())

            assertFailsWith<CoreDriverException> {
                driver.execute(CoreCommand.SendMessage(sessionId = "s-1", text = "   "))
            }

            val appSnap = driver.snapshotApplication()
            assertEquals(EngineState.Running, appSnap.engineState)

            val subA = async {
                withTimeout(5_000) {
                    driver.observeEvents(afterSeq = appSnap.latestSeq).first {
                        it is EventStreamItem.Event &&
                            it.envelope.eventType == DomainEventType.UserLoggedOut &&
                            it.envelope.seq > appSnap.latestSeq
                    }
                }
            }
            val subB = async {
                withTimeout(5_000) {
                    driver.observeEvents(afterSeq = appSnap.latestSeq).first {
                        it is EventStreamItem.Event &&
                            it.envelope.eventType == DomainEventType.UserLoggedOut &&
                            it.envelope.seq > appSnap.latestSeq
                    }
                }
            }
            driver.execute(CoreCommand.Logout)
            val evA = subA.await() as EventStreamItem.Event
            val evB = subB.await() as EventStreamItem.Event
            assertTrue(evA.envelope.seq > appSnap.latestSeq)
            assertTrue(evB.envelope.seq > appSnap.latestSeq)

            val elapsed = measureTime { driver.shutdown() }
            assertTrue(elapsed.inWholeMilliseconds < 500, "shutdown took ${elapsed.inWholeMilliseconds}ms")

            val reopened = createDesktopChatCoreDriver(
                baseUrl = "http://127.0.0.1:9",
                dataDir = dir.absolutePath,
            )
            reopened.start()
            assertEquals(driver.deviceId(), reopened.deviceId())
            reopened.shutdown()
        } finally {
            dir.deleteRecursively()
        }
    }
}

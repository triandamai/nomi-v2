package ai.nomi.data

import ai.nomi.sdk.ConnectionState
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs

@OptIn(ExperimentalCoroutinesApi::class)
class RealtimeReconnectMonitorTest {
    @Test
    fun autoRetriesUpToTenTimesEveryTenSecondsThenExhausts() = runTest {
        val connection = MutableStateFlow<ConnectionState>(ConnectionState.Connected("u1"))
        var reconnectCalls = 0
        val monitor = RealtimeReconnectMonitor()

        monitor.start(backgroundScope, connection) { reconnectCalls++ }
        runCurrent()
        assertEquals(RealtimeReconnectState.Healthy, monitor.state.value)

        // Socket drops after idle
        connection.value = ConnectionState.Waiting(retryInMs = 5_000u, attempt = 1u)
        runCurrent()

        for (expectedAttempt in 1..REALTIME_MAX_RECONNECT_ATTEMPTS) {
            val retrying = assertIs<RealtimeReconnectState.Retrying>(monitor.state.value)
            assertEquals(expectedAttempt, retrying.attempt)
            assertEquals(REALTIME_MAX_RECONNECT_ATTEMPTS, retrying.maxAttempts)
            assertEquals(expectedAttempt - 1, reconnectCalls)

            advanceTimeBy(REALTIME_RECONNECT_INTERVAL_MS)
            runCurrent()
            assertEquals(expectedAttempt, reconnectCalls)
        }

        val exhausted = assertIs<RealtimeReconnectState.Exhausted>(monitor.state.value)
        assertEquals(REALTIME_MAX_RECONNECT_ATTEMPTS, exhausted.maxAttempts)
        assertEquals(REALTIME_MAX_RECONNECT_ATTEMPTS, reconnectCalls)
    }

    @Test
    fun manualRetryNowSkipsTenSecondWaitImmediately() = runTest {
        val connection = MutableStateFlow<ConnectionState>(ConnectionState.Waiting(retryInMs = 10_000u, attempt = 1u))
        var reconnectCalls = 0
        val monitor = RealtimeReconnectMonitor()

        monitor.start(backgroundScope, connection) { reconnectCalls++ }
        runCurrent()
        assertEquals(RealtimeReconnectState.Retrying(1, 10), monitor.state.value)
        assertEquals(0, reconnectCalls)

        // User taps "Retry now" after only 1 second
        advanceTimeBy(1_000L)
        monitor.retryNow()
        runCurrent()

        assertEquals(1, reconnectCalls)
        assertEquals(RealtimeReconnectState.Retrying(2, 10), monitor.state.value)
    }

    @Test
    fun reconnectingResetsToHealthyAndCancelsPendingRetries() = runTest {
        val connection = MutableStateFlow<ConnectionState>(ConnectionState.Waiting(retryInMs = 10_000u, attempt = 1u))
        var reconnectCalls = 0
        val monitor = RealtimeReconnectMonitor()

        monitor.start(backgroundScope, connection) { reconnectCalls++ }
        runCurrent()
        assertEquals(RealtimeReconnectState.Retrying(1, 10), monitor.state.value)

        // Attempt 1 runs
        advanceTimeBy(REALTIME_RECONNECT_INTERVAL_MS)
        runCurrent()
        assertEquals(1, reconnectCalls)
        assertEquals(RealtimeReconnectState.Retrying(2, 10), monitor.state.value)

        // Socket reconnects
        connection.value = ConnectionState.Connected("u1")
        runCurrent()
        assertEquals(RealtimeReconnectState.Healthy, monitor.state.value)

        // No further reconnect calls after recovery
        advanceTimeBy(REALTIME_RECONNECT_INTERVAL_MS * 5)
        runCurrent()
        assertEquals(1, reconnectCalls)
        assertEquals(RealtimeReconnectState.Healthy, monitor.state.value)
    }

    @Test
    fun idleStateOrStopCancelsRetryLoop() = runTest {
        val connection = MutableStateFlow<ConnectionState>(ConnectionState.Waiting(retryInMs = 10_000u, attempt = 1u))
        var reconnectCalls = 0
        val monitor = RealtimeReconnectMonitor()

        monitor.start(backgroundScope, connection) { reconnectCalls++ }
        runCurrent()
        assertEquals(RealtimeReconnectState.Retrying(1, 10), monitor.state.value)

        connection.value = ConnectionState.Idle
        runCurrent()
        assertEquals(RealtimeReconnectState.Healthy, monitor.state.value)

        advanceTimeBy(REALTIME_RECONNECT_INTERVAL_MS * 3)
        runCurrent()
        assertEquals(0, reconnectCalls)
    }
}

package ai.nomi.data

import ai.nomi.sdk.ConnectionState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.selects.onTimeout
import kotlinx.coroutines.selects.select

const val REALTIME_MAX_RECONNECT_ATTEMPTS = 10
const val REALTIME_RECONNECT_INTERVAL_MS = 10_000L
private const val FINAL_ATTEMPT_GRACE_MS = 3_000L

/** Lifecycle of the realtime socket's auto-retry loop after a disconnect. */
sealed interface RealtimeReconnectState {
    /** Socket is connected or idle (signed out / not started). */
    data object Healthy : RealtimeReconnectState

    /** Waiting [REALTIME_RECONNECT_INTERVAL_MS] (or for manual retry) before attempt [attempt] of [maxAttempts]. */
    data class Retrying(
        val attempt: Int,
        val maxAttempts: Int = REALTIME_MAX_RECONNECT_ATTEMPTS,
    ) : RealtimeReconnectState

    /** Exhausted all [maxAttempts] reconnect attempts without re-establishing the live connection. */
    data class Exhausted(
        val maxAttempts: Int = REALTIME_MAX_RECONNECT_ATTEMPTS,
    ) : RealtimeReconnectState
}

/**
 * Watches the engine's [ConnectionState] and drives bounded auto-retries when the realtime socket drops
 * (e.g. after the app is idled for a long time):
 * - retries up to [maxAttempts] times, waiting [retryIntervalMs] between attempts;
 * - exposes [state] so the UI can show a snackbar with a "Retry now" button ([retryNow]);
 * - resets immediately to [RealtimeReconnectState.Healthy] when the socket reconnects;
 * - transitions to [RealtimeReconnectState.Exhausted] once all attempts fail so the UI can show the overlay sheet.
 */
class RealtimeReconnectMonitor(
    private val maxAttempts: Int = REALTIME_MAX_RECONNECT_ATTEMPTS,
    private val retryIntervalMs: Long = REALTIME_RECONNECT_INTERVAL_MS,
    private val finalAttemptGraceMs: Long = FINAL_ATTEMPT_GRACE_MS,
    private val log: (String) -> Unit = {},
) {
    private val mutableState = MutableStateFlow<RealtimeReconnectState>(RealtimeReconnectState.Healthy)
    val state: StateFlow<RealtimeReconnectState> = mutableState.asStateFlow()

    private val retryNowSignals = Channel<Unit>(Channel.CONFLATED)
    private var watchJob: Job? = null
    private var retryJob: Job? = null

    fun start(
        scope: CoroutineScope,
        connection: StateFlow<ConnectionState>,
        onReconnect: () -> Unit,
    ) {
        stop()
        watchJob = scope.launch {
            connection.collect { conn ->
                when (conn) {
                    is ConnectionState.Connected, ConnectionState.Idle -> {
                        cancelRetryLoop()
                        if (mutableState.value !is RealtimeReconnectState.Healthy) {
                            mutableState.value = RealtimeReconnectState.Healthy
                        }
                    }
                    is ConnectionState.Waiting -> {
                        if (retryJob?.isActive != true && mutableState.value !is RealtimeReconnectState.Exhausted) {
                            startRetryLoop(scope, connection, onReconnect)
                        }
                    }
                    ConnectionState.Connecting -> Unit
                }
            }
        }
    }

    /** Skips the remaining wait for the current retry attempt and triggers reconnect immediately. */
    fun retryNow() {
        retryNowSignals.trySend(Unit)
    }

    fun stop() {
        watchJob?.cancel()
        watchJob = null
        cancelRetryLoop()
        mutableState.value = RealtimeReconnectState.Healthy
    }

    private fun cancelRetryLoop() {
        retryJob?.cancel()
        retryJob = null
        retryNowSignals.tryReceive()
    }

    private fun startRetryLoop(
        scope: CoroutineScope,
        connection: StateFlow<ConnectionState>,
        onReconnect: () -> Unit,
    ) {
        retryNowSignals.tryReceive()
        retryJob = scope.launch {
            for (attempt in 1..maxAttempts) {
                mutableState.value = RealtimeReconnectState.Retrying(attempt, maxAttempts)
                log("realtime: disconnected, retrying $attempt/$maxAttempts in ${retryIntervalMs}ms")
                val manual = awaitIntervalOrManualRetry()
                if (connection.value is ConnectionState.Connected || connection.value is ConnectionState.Idle) {
                    mutableState.value = RealtimeReconnectState.Healthy
                    return@launch
                }
                log("realtime: reconnect attempt $attempt/$maxAttempts${if (manual) " (manual)" else ""}")
                onReconnect()
            }
            if (connection.value is ConnectionState.Connecting) {
                delay(finalAttemptGraceMs)
            }
            if (connection.value is ConnectionState.Connected || connection.value is ConnectionState.Idle) {
                mutableState.value = RealtimeReconnectState.Healthy
                return@launch
            }
            log("realtime: failed to reconnect after $maxAttempts attempts")
            mutableState.value = RealtimeReconnectState.Exhausted(maxAttempts)
        }
    }

    @OptIn(ExperimentalCoroutinesApi::class)
    private suspend fun awaitIntervalOrManualRetry(): Boolean = select {
        retryNowSignals.onReceive { true }
        onTimeout(retryIntervalMs) { false }
    }
}

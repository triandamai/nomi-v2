package ai.nomi.data

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorEvent
import ai.nomi.network.ApiException
import ai.nomi.sdk.NomiException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

/** App-wide reactive holder for the currently shown error overlay bottom sheet. */
class AppErrorCenter {
    private val mutableCurrent = MutableStateFlow<AppErrorEvent?>(null)
    val current: StateFlow<AppErrorEvent?> = mutableCurrent.asStateFlow()

    fun report(error: AppError, onRetry: (() -> Unit)? = null) {
        mutableCurrent.update { AppErrorEvent(error, onRetry) }
    }

    fun report(throwable: Throwable, onRetry: (() -> Unit)? = null) {
        report(Executor.classify(throwable), onRetry)
    }

    fun dismiss() {
        mutableCurrent.update { null }
    }
}

/**
 * Central thread-safe coroutine executor and error classifier for the native app.
 *
 * Serializes concurrent [run] / [runReporting] calls sharing the same [key] (defaulting to
 * `context`) via a KMP-safe per-key [Mutex] with coroutine-context re-entrancy tracking so
 * concurrent callers across threads never race and nested calls on the same coroutine never
 * deadlock.
 */
object Executor {
    private class KeyLock {
        val mutex = Mutex()
        var waiters = 0
    }

    private class HeldKeys(val keys: Set<String>) : AbstractCoroutineContextElement(Key) {
        companion object Key : CoroutineContext.Key<HeldKeys>
    }

    private val registryLock = Mutex()
    private val keyLocks = mutableMapOf<String, KeyLock>()

    @PublishedApi
    internal suspend fun <T> withKeyLock(key: String, block: suspend () -> T): T {
        val held = currentCoroutineContext()[HeldKeys]?.keys.orEmpty()
        if (key in held) return block()

        val entry = registryLock.withLock {
            val lock = keyLocks.getOrPut(key) { KeyLock() }
            lock.waiters++
            lock
        }
        var acquired = false
        try {
            entry.mutex.lock()
            acquired = true
            return withContext(HeldKeys(held + key)) { block() }
        } finally {
            if (acquired) {
                entry.mutex.unlock()
            }
            withContext(NonCancellable) {
                registryLock.withLock {
                    entry.waiters--
                    if (entry.waiters == 0 && keyLocks[key] === entry) {
                        keyLocks.remove(key)
                    }
                }
            }
        }
    }

    /** Classifies any [Throwable] from the Rust SDK, HTTP layer, or platform into a concrete [AppError]. */
    fun classify(throwable: Throwable): AppError {
        val raw = buildTechnicalDetails(throwable)
        return when (throwable) {
            is SessionEndedException -> AppError.SessionEnded(technicalDetails = raw)
            is ApiException -> classifyHttp(throwable.status, throwable.message, raw)
            is NomiException.Unauthorized -> AppError.Unauthorized(technicalDetails = raw)
            is NomiException.Http -> classifyHttp(throwable.status.toInt(), throwable.reason, raw)
            is NomiException.AccountClosed, is NomiException.NotSignedIn -> AppError.SessionEnded(technicalDetails = raw)
            is NomiException.Network -> classifyNetworkReason(throwable.reason, raw)
            is NomiException.InvalidResponse -> AppError.InvalidResponse(technicalDetails = raw)
            is NomiException.Storage -> AppError.Storage(technicalDetails = raw)
            is NomiException.Internal -> classifyMessageFallback(throwable.reason, raw)
            else -> classifyMessageFallback(throwable.message.orEmpty(), raw)
        }
    }

    /**
     * Runs [block] serialized per [key] (defaults to [context]), always rethrows
     * [CancellationException], logs any other failure, and invokes [onError] with both the
     * classified [AppError] and original [Throwable].
     */
    suspend inline fun <T> run(
        context: String = "app",
        key: String = context,
        crossinline onError: (AppError, Throwable) -> Unit,
        crossinline block: suspend () -> T,
    ): T? = withKeyLock(key) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (t: Throwable) {
            val classified = classify(t)
            println("nomi: $context failed [${classified.code}]: ${classified.technicalDetails ?: t}")
            onError(classified, t)
            null
        }
    }

    /** Classifies and logs a failure already captured in a [Result], invoking [onError] with the classified [AppError]. */
    inline fun handle(
        throwable: Throwable,
        context: String = "app",
        onError: (AppError, Throwable) -> Unit,
    ) {
        if (throwable is CancellationException) throw throwable
        val classified = classify(throwable)
        println("nomi: $context failed [${classified.code}]: ${classified.technicalDetails ?: throwable}")
        onError(classified, throwable)
    }

    /** Runs [block] serialized per [key] and surfaces any failure directly in [center]'s overlay bottom sheet. */
    suspend inline fun <T> runReporting(
        center: AppErrorCenter,
        context: String = "app",
        key: String = context,
        noinline onRetry: (() -> Unit)? = null,
        crossinline block: suspend () -> T,
    ): T? = run(
        context = context,
        key = key,
        onError = { error, _ -> center.report(error, onRetry) },
        block = block,
    )

    private fun classifyHttp(status: Int, body: String?, raw: String): AppError {
        val classified = ai.nomi.sdk.classifyHttpError(status.toUShort(), body.orEmpty())
        return classified.kind.toAppError(
            status = status,
            serverMessage = classified.serverMessage,
            raw = raw,
        )
    }

    private fun classifyNetworkReason(reason: String, raw: String): AppError =
        ai.nomi.sdk.classifyNetworkError(reason).toAppError(raw = raw)

    private fun classifyMessageFallback(message: String, raw: String): AppError =
        ai.nomi.sdk.classifyMessageError(message).toAppError(raw = raw)

    private fun ai.nomi.sdk.ErrorKind.toAppError(
        status: Int = 0,
        serverMessage: String? = null,
        raw: String,
    ): AppError = when (this) {
        ai.nomi.sdk.ErrorKind.DEVICE_CLOCK_SKEW -> AppError.DeviceClockSkew(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.TLS_ERROR -> AppError.TlsError(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.NO_INTERNET -> AppError.NoInternet(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.CONNECTION_FAILED -> AppError.ConnectionFailed(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.TIMEOUT -> AppError.Timeout(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.UNAUTHORIZED -> AppError.Unauthorized(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.FORBIDDEN -> AppError.Forbidden(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.RATE_LIMITED -> AppError.RateLimited(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.SERVER_ERROR -> AppError.ServerError(status = status, technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.CLIENT_ERROR -> AppError.ClientError(
            status = status,
            message = serverMessage ?: "The server rejected this request (HTTP $status).",
            technicalDetails = raw,
        )
        ai.nomi.sdk.ErrorKind.SESSION_ENDED -> AppError.SessionEnded(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.INVALID_RESPONSE -> AppError.InvalidResponse(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.STORAGE -> AppError.Storage(technicalDetails = raw)
        ai.nomi.sdk.ErrorKind.UNKNOWN -> AppError.Unknown(technicalDetails = raw)
    }

    private fun buildTechnicalDetails(throwable: Throwable): String {
        val parts = mutableListOf<String>()
        var current: Throwable? = throwable
        var depth = 0
        while (current != null && depth < 5) {
            val line = when (current) {
                is NomiException.Network -> "NomiException.Network: ${current.reason}"
                is NomiException.Http -> "NomiException.Http(${current.status}): ${current.reason}"
                is NomiException.InvalidResponse -> "NomiException.InvalidResponse: ${current.reason}"
                is NomiException.Storage -> "NomiException.Storage: ${current.reason}"
                is NomiException.Internal -> "NomiException.Internal: ${current.reason}"
                else -> current.message?.takeIf { it.isNotBlank() }?.let { "${current::class.simpleName}: $it" }
                    ?: (current::class.simpleName ?: "Throwable")
            }
            if (line !in parts) parts.add(line)
            current = current.cause
            depth++
        }
        return parts.joinToString("\nCaused by: ")
    }
}

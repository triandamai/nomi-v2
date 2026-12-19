package ai.nomi.data

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorEvent
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.classifyMessageError
import ai.nomi.driver.toAppError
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

    fun classify(throwable: Throwable): AppError {
        val raw = buildTechnicalDetails(throwable)
        val mapped = when (throwable) {
            is CoreDriverException -> throwable.error.toAppError()
            else -> classifyMessageError(throwable.message.orEmpty()).toAppError()
        }
        return if (mapped.technicalDetails != null) mapped else mapped.withTechnicalDetails(raw)
    }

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

    private fun AppError.withTechnicalDetails(raw: String): AppError = when (this) {
        is AppError.DeviceClockSkew -> copy(technicalDetails = raw)
        is AppError.TlsError -> copy(technicalDetails = raw)
        is AppError.NoInternet -> copy(technicalDetails = raw)
        is AppError.ConnectionFailed -> copy(technicalDetails = raw)
        is AppError.Timeout -> copy(technicalDetails = raw)
        is AppError.Unauthorized -> copy(technicalDetails = raw)
        is AppError.Forbidden -> copy(technicalDetails = raw)
        is AppError.RateLimited -> copy(technicalDetails = raw)
        is AppError.ServerError -> copy(technicalDetails = raw)
        is AppError.ClientError -> copy(technicalDetails = raw)
        is AppError.SessionEnded -> copy(technicalDetails = raw)
        is AppError.InvalidResponse -> copy(technicalDetails = raw)
        is AppError.RealtimeDisconnected -> copy(technicalDetails = raw)
        is AppError.Storage -> copy(technicalDetails = raw)
        is AppError.Unknown -> copy(technicalDetails = raw)
    }

    private fun buildTechnicalDetails(throwable: Throwable): String {
        val parts = mutableListOf<String>()
        var current: Throwable? = throwable
        var depth = 0
        while (current != null && depth < 5) {
            val line = when (current) {
                is CoreDriverException -> "${current.error::class.simpleName}: ${current.error.userMessage}"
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

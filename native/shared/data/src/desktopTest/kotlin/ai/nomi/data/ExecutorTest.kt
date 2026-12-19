package ai.nomi.data

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorCategory
import ai.nomi.driver.AuthErrorKind
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.EngineLifecycleState
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.toAppError
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.runTest
import java.util.concurrent.atomic.AtomicInteger
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertIs
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class ExecutorTest {
    @Test
    fun classifiesClockSkewAndTlsErrors() {
        val clock = assertIs<AppError.DeviceClockSkew>(
            Executor.classify(
                CoreDriverException(
                    CoreError.NetworkError(
                        kind = NetworkErrorKind.ClockSkew,
                        retryable = false,
                        userMessage = "Your device clock looks off.",
                        detail = "certificate not valid yet: verification time 1792375050",
                    ),
                ),
            ),
        )
        assertEquals("TLS_CLOCK_SKEW", clock.code)
        assertEquals(AppErrorCategory.Clock, clock.category)
        assertTrue(clock.technicalDetails.orEmpty().contains("1792375050"))

        val tls = assertIs<AppError.TlsError>(
            Executor.classify(
                CoreDriverException(
                    CoreError.NetworkError(
                        kind = NetworkErrorKind.Tls,
                        retryable = false,
                        userMessage = "Couldn't establish a secure connection.",
                        detail = "UnknownIssuer",
                    ),
                ),
            ),
        )
        assertEquals(AppErrorCategory.Security, tls.category)
    }

    @Test
    fun classifiesNetworkErrors() {
        assertIs<AppError.NoInternet>(
            Executor.classify(
                CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "You appear to be offline.")),
            ),
        )
        assertIs<AppError.Timeout>(
            Executor.classify(
                CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Timeout, userMessage = "The request took too long.")),
            ),
        )
        assertIs<AppError.ConnectionFailed>(
            Executor.classify(
                CoreDriverException(CoreError.NetworkError(NetworkErrorKind.ConnectionFailed, userMessage = "Couldn't reach Nomi.")),
            ),
        )
    }

    @Test
    fun classifiesStructuredDriverErrorsWithoutRawHttpCodes() {
        val auth = assertIs<AppError.Unauthorized>(
            Executor.classify(CoreDriverException(CoreError.AuthenticationError(AuthErrorKind.InvalidCredentials, "Wrong credentials."))),
        )
        val forbidden = assertIs<AppError.Forbidden>(
            Executor.classify(CoreDriverException(CoreError.PermissionError("Access denied."))),
        )
        val rate = assertIs<AppError.RateLimited>(
            Executor.classify(CoreDriverException(CoreError.RateLimitError(retryAfterSecs = 30, userMessage = "Slow down."))),
        )
        val lifecycle = assertIs<AppError.SessionEnded>(
            Executor.classify(CoreDriverException(CoreError.EngineLifecycleError(EngineLifecycleState.AccountClosed, "Session closed."))),
        )
        val storage = assertIs<AppError.Storage>(
            Executor.classify(CoreDriverException(CoreError.DatabaseError(userMessage = "Storage failed."))),
        )
        val validation = assertIs<AppError.ClientError>(
            Executor.classify(CoreDriverException(CoreError.ValidationError(code = "invalid_format", userMessage = "Email is invalid"))),
        )
        assertEquals("Email is invalid", validation.message)
        assertIs<AppError.Storage>(Executor.classify(IllegalStateException("SQLite disk full")))
        assertIs<AppError.Unknown>(Executor.classify(IllegalStateException("something weird")))

        listOf(auth, forbidden, rate, lifecycle, storage, validation).forEach { err ->
            assertFalse(Regex("""HTTP[ _]\d{3}""").containsMatchIn(err.message), "leaked HTTP code in ${err.message}")
            assertFalse(Regex("""HTTP[ _]\d{3}""").containsMatchIn(err.code), "leaked HTTP code in ${err.code}")
        }
        assertEquals(CoreError.AuthenticationError(AuthErrorKind.SignedOutElsewhere, "Signed out.").toAppError()::class, AppError.SessionEnded::class)
    }

    @Test
    fun runAlwaysRethrowsCancellationException() = runTest {
        var called = false
        assertFailsWith<CancellationException> {
            Executor.run(
                context = "test-cancel",
                onError = { _, _ -> called = true },
            ) {
                throw CancellationException("cancelled")
            }
        }
        assertEquals(false, called)
    }

    @Test
    fun runReportingPublishesAndDismissesInCenter() = runTest {
        val center = AppErrorCenter()
        assertNull(center.current.value)

        var retried = false
        val result = Executor.runReporting(
            center = center,
            context = "test-report",
            onRetry = { retried = true },
        ) {
            throw CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Timeout, userMessage = "operation timed out"))
        }

        assertNull(result)
        val event = assertNotNull(center.current.value)
        assertIs<AppError.Timeout>(event.error)
        event.onRetry?.invoke()
        assertTrue(retried)

        center.dismiss()
        assertNull(center.current.value)
    }

    @Test
    fun runSerializesConcurrentCallsWithSameContextAcrossThreads() = runBlocking(Dispatchers.Default) {
        var nonAtomicCounter = 0
        val active = AtomicInteger(0)
        val maxActive = AtomicInteger(0)

        val jobs = (1..25).map {
            async(Dispatchers.Default) {
                Executor.run(
                    context = "shared-op",
                    onError = { _, t -> throw t },
                ) {
                    val now = active.incrementAndGet()
                    maxActive.accumulateAndGet(now, ::maxOf)
                    val snapshot = nonAtomicCounter
                    delay(2)
                    nonAtomicCounter = snapshot + 1
                    active.decrementAndGet()
                }
            }
        }
        jobs.awaitAll()

        assertEquals(1, maxActive.get(), "concurrent calls with the same key must never overlap")
        assertEquals(25, nonAtomicCounter)
    }

    @Test
    fun runAllowsConcurrentCallsWithDifferentContexts() = runBlocking(Dispatchers.Default) {
        val firstStarted = CompletableDeferred<Unit>()
        val secondStarted = CompletableDeferred<Unit>()

        val first = async(Dispatchers.Default) {
            Executor.run(context = "ctx-a", onError = { _, _ -> }) {
                firstStarted.complete(Unit)
                secondStarted.await()
                "a"
            }
        }
        val second = async(Dispatchers.Default) {
            Executor.run(context = "ctx-b", onError = { _, _ -> }) {
                secondStarted.complete(Unit)
                firstStarted.await()
                "b"
            }
        }

        assertEquals("a", first.await())
        assertEquals("b", second.await())
    }

    @Test
    fun runSupportsReentrantCallsWithSameContext() = runTest {
        val result = Executor.run(context = "nested", onError = { _, _ -> }) {
            Executor.run(context = "nested", onError = { _, _ -> }) {
                42
            }
        }
        assertEquals(42, result)
    }

    @Test
    fun runReleasesLockWhenRunnerOrWaiterIsCancelled() = runBlocking(Dispatchers.Default) {
        val entered = CompletableDeferred<Unit>()
        val holder = launch(Dispatchers.Default) {
            Executor.run(context = "cancel-lock", onError = { _, _ -> }) {
                entered.complete(Unit)
                delay(10_000)
            }
        }
        entered.await()

        val waiter = launch(Dispatchers.Default) {
            Executor.run(context = "cancel-lock", onError = { _, _ -> }) {
                delay(10_000)
            }
        }
        delay(20)
        waiter.cancel()
        holder.cancel()
        waiter.join()
        holder.join()

        val after = Executor.run(context = "cancel-lock", onError = { _, _ -> }) { "ok" }
        assertEquals("ok", after)
    }
}

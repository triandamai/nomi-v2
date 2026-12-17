package ai.nomi.data

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorCategory
import ai.nomi.network.ApiException
import ai.nomi.sdk.NomiException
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
import kotlin.test.assertIs
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class ExecutorTest {
    @Test
    fun classifiesAndroidClockSkewCertificateError() {
        val raw = NomiException.Network(
            reason = "error sending request for url (https://api-staging.nomi.build/api/auth/login): " +
                "client error (Connect): invalid peer certificate: certificate not valid yet: " +
                "verification time 1792375050 (UNIX), but certificate is not valid before 1793533164 (1158114 seconds in future)",
        )
        val classified = Executor.classify(raw)
        val clock = assertIs<AppError.DeviceClockSkew>(classified)
        assertEquals("TLS_CLOCK_SKEW", clock.code)
        assertEquals(AppErrorCategory.Clock, clock.category)
        assertTrue(clock.technicalDetails.orEmpty().contains("1792375050"))
    }

    @Test
    fun classifiesOtherTlsErrors() {
        val classified = Executor.classify(
            NomiException.Network(reason = "client error (Connect): invalid peer certificate: UnknownIssuer"),
        )
        assertIs<AppError.TlsError>(classified)
        assertEquals(AppErrorCategory.Security, classified.category)
    }

    @Test
    fun classifiesDnsAndOfflineErrors() {
        val classified = Executor.classify(
            NomiException.Network(reason = "dns error: failed to lookup address information: No address associated with hostname"),
        )
        assertIs<AppError.NoInternet>(classified)
        assertEquals(AppErrorCategory.Network, classified.category)
    }

    @Test
    fun classifiesTimeoutErrors() {
        val classified = Executor.classify(
            NomiException.Network(reason = "operation timed out"),
        )
        assertIs<AppError.Timeout>(classified)
    }

    @Test
    fun classifiesGenericConnectErrors() {
        val classified = Executor.classify(
            NomiException.Network(reason = "client error (Connect): tcp connect error: Connection refused"),
        )
        assertIs<AppError.ConnectionFailed>(classified)
    }

    @Test
    fun classifiesHttpStatusCodes() {
        assertIs<AppError.Unauthorized>(Executor.classify(ApiException(401, "nope")))
        assertIs<AppError.Forbidden>(Executor.classify(ApiException(403, "denied")))
        assertIs<AppError.RateLimited>(Executor.classify(ApiException(429, "slow down")))

        val server = assertIs<AppError.ServerError>(Executor.classify(ApiException(503, "unavailable")))
        assertEquals(503, server.status)
        assertEquals("HTTP_503", server.code)

        val client = assertIs<AppError.ClientError>(Executor.classify(ApiException(422, "Email is invalid")))
        assertEquals(422, client.status)
        assertEquals("Email is invalid", client.message)

        val jsonClient = assertIs<AppError.ClientError>(Executor.classify(NomiException.Http(400u, """{"error":"bad"}""")))
        assertTrue(jsonClient.message.contains("400"))
    }

    @Test
    fun classifiesSdkSessionStorageInvalidResponseAndUnknown() {
        assertIs<AppError.Unauthorized>(Executor.classify(NomiException.Unauthorized()))
        assertIs<AppError.SessionEnded>(Executor.classify(SessionEndedException()))
        assertIs<AppError.SessionEnded>(Executor.classify(NomiException.AccountClosed()))
        assertIs<AppError.SessionEnded>(Executor.classify(NomiException.NotSignedIn()))
        assertIs<AppError.InvalidResponse>(Executor.classify(NomiException.InvalidResponse("bad json")))
        assertIs<AppError.Storage>(Executor.classify(NomiException.Storage("sqlite busy")))
        assertIs<AppError.Storage>(Executor.classify(IllegalStateException("SQLite disk full")))
        assertIs<AppError.Unknown>(Executor.classify(IllegalStateException("something weird")))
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
            throw NomiException.Network("operation timed out")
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

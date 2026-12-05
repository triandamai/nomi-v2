package ai.nomi.data

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorCategory
import ai.nomi.network.ApiException
import ai.nomi.sdk.NomiException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertIs
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class AppErrorHandlerTest {
    @Test
    fun classifiesAndroidClockSkewCertificateError() {
        val raw = NomiException.Network(
            reason = "error sending request for url (https://api-staging.nomi.build/api/auth/login): " +
                "client error (Connect): invalid peer certificate: certificate not valid yet: " +
                "verification time 1792375050 (UNIX), but certificate is not valid before 1793533164 (1158114 seconds in future)",
        )
        val classified = AppErrorHandler.classify(raw)
        val clock = assertIs<AppError.DeviceClockSkew>(classified)
        assertEquals("TLS_CLOCK_SKEW", clock.code)
        assertEquals(AppErrorCategory.Clock, clock.category)
        assertTrue(clock.technicalDetails.orEmpty().contains("1792375050"))
    }

    @Test
    fun classifiesOtherTlsErrors() {
        val classified = AppErrorHandler.classify(
            NomiException.Network(reason = "client error (Connect): invalid peer certificate: UnknownIssuer"),
        )
        assertIs<AppError.TlsError>(classified)
        assertEquals(AppErrorCategory.Security, classified.category)
    }

    @Test
    fun classifiesDnsAndOfflineErrors() {
        val classified = AppErrorHandler.classify(
            NomiException.Network(reason = "dns error: failed to lookup address information: No address associated with hostname"),
        )
        assertIs<AppError.NoInternet>(classified)
        assertEquals(AppErrorCategory.Network, classified.category)
    }

    @Test
    fun classifiesTimeoutErrors() {
        val classified = AppErrorHandler.classify(
            NomiException.Network(reason = "operation timed out"),
        )
        assertIs<AppError.Timeout>(classified)
    }

    @Test
    fun classifiesGenericConnectErrors() {
        val classified = AppErrorHandler.classify(
            NomiException.Network(reason = "client error (Connect): tcp connect error: Connection refused"),
        )
        assertIs<AppError.ConnectionFailed>(classified)
    }

    @Test
    fun classifiesHttpStatusCodes() {
        assertIs<AppError.Unauthorized>(AppErrorHandler.classify(ApiException(401, "nope")))
        assertIs<AppError.Forbidden>(AppErrorHandler.classify(ApiException(403, "denied")))
        assertIs<AppError.RateLimited>(AppErrorHandler.classify(ApiException(429, "slow down")))

        val server = assertIs<AppError.ServerError>(AppErrorHandler.classify(ApiException(503, "unavailable")))
        assertEquals(503, server.status)
        assertEquals("HTTP_503", server.code)

        val client = assertIs<AppError.ClientError>(AppErrorHandler.classify(ApiException(422, "Email is invalid")))
        assertEquals(422, client.status)
        assertEquals("Email is invalid", client.message)

        val jsonClient = assertIs<AppError.ClientError>(AppErrorHandler.classify(NomiException.Http(400u, """{"error":"bad"}""")))
        assertTrue(jsonClient.message.contains("400"))
    }

    @Test
    fun classifiesSdkSessionStorageInvalidResponseAndUnknown() {
        assertIs<AppError.Unauthorized>(AppErrorHandler.classify(NomiException.Unauthorized()))
        assertIs<AppError.SessionEnded>(AppErrorHandler.classify(SessionEndedException()))
        assertIs<AppError.SessionEnded>(AppErrorHandler.classify(NomiException.AccountClosed()))
        assertIs<AppError.SessionEnded>(AppErrorHandler.classify(NomiException.NotSignedIn()))
        assertIs<AppError.InvalidResponse>(AppErrorHandler.classify(NomiException.InvalidResponse("bad json")))
        assertIs<AppError.Storage>(AppErrorHandler.classify(NomiException.Storage("sqlite busy")))
        assertIs<AppError.Storage>(AppErrorHandler.classify(IllegalStateException("SQLite disk full")))
        assertIs<AppError.Unknown>(AppErrorHandler.classify(IllegalStateException("something weird")))
    }

    @Test
    fun runAlwaysRethrowsCancellationException() = runTest {
        var called = false
        assertFailsWith<CancellationException> {
            AppErrorHandler.run(
                context = "test",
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
        val result = AppErrorHandler.runReporting(
            center = center,
            context = "test",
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
}

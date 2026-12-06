package ai.nomi.data

import ai.nomi.core.AppError
import ai.nomi.core.AppErrorEvent
import ai.nomi.network.ApiException
import ai.nomi.sdk.NomiException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

private const val HTTP_UNAUTHORIZED = 401
private const val HTTP_FORBIDDEN = 403
private const val HTTP_TOO_MANY_REQUESTS = 429
private const val HTTP_SERVER_MIN = 500
private const val HTTP_CLIENT_MIN = 400
private const val MAX_CLEAN_MESSAGE_LEN = 180

/** App-wide reactive holder for the currently shown error overlay bottom sheet. */
class AppErrorCenter {
    private val mutableCurrent = MutableStateFlow<AppErrorEvent?>(null)
    val current: StateFlow<AppErrorEvent?> = mutableCurrent.asStateFlow()

    fun report(error: AppError, onRetry: (() -> Unit)? = null) {
        mutableCurrent.value = AppErrorEvent(error, onRetry)
    }

    fun report(throwable: Throwable, onRetry: (() -> Unit)? = null) {
        report(AppErrorHandler.classify(throwable), onRetry)
    }

    fun dismiss() {
        mutableCurrent.value = null
    }
}

/**
 * Central error classifier and coroutine-safe runner for the native app.
 * Replaces ad-hoc `try/catch` blocks with exhaustive [AppError] classification and consistent logging.
 */
object AppErrorHandler {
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
     * Runs [block], always rethrows [CancellationException], logs any other failure, and invokes [onError]
     * with both the classified [AppError] and original [Throwable].
     */
    suspend inline fun <T> run(
        context: String = "app",
        crossinline onError: (AppError, Throwable) -> Unit,
        crossinline block: suspend () -> T,
    ): T? = try {
        block()
    } catch (e: CancellationException) {
        throw e
    } catch (t: Throwable) {
        val classified = classify(t)
        println("nomi: $context failed [${classified.code}]: ${classified.technicalDetails ?: t}")
        onError(classified, t)
        null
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

    /** Runs [block] and surfaces any failure directly in [center]'s overlay bottom sheet. */
    suspend inline fun <T> runReporting(
        center: AppErrorCenter,
        context: String = "app",
        noinline onRetry: (() -> Unit)? = null,
        crossinline block: suspend () -> T,
    ): T? = run(
        context = context,
        onError = { error, _ -> center.report(error, onRetry) },
        block = block,
    )

    private fun classifyHttp(status: Int, body: String?, raw: String): AppError = when {
        status == HTTP_UNAUTHORIZED -> AppError.Unauthorized(technicalDetails = raw)
        status == HTTP_FORBIDDEN -> AppError.Forbidden(technicalDetails = raw)
        status == HTTP_TOO_MANY_REQUESTS -> AppError.RateLimited(technicalDetails = raw)
        status >= HTTP_SERVER_MIN -> AppError.ServerError(status = status, technicalDetails = raw)
        status >= HTTP_CLIENT_MIN -> AppError.ClientError(
            status = status,
            message = cleanServerMessage(body) ?: "The server rejected this request (HTTP $status).",
            technicalDetails = raw,
        )
        else -> AppError.Unknown(technicalDetails = raw)
    }

    private fun classifyNetworkReason(reason: String, raw: String): AppError {
        val lower = reason.lowercase()
        return when {
            lower.contains("not valid yet") ||
                lower.contains("not valid before") ||
                lower.contains("not valid after") ||
                lower.contains("certificate expired") ||
                lower.contains("expired certificate") ||
                lower.contains("verification time") -> AppError.DeviceClockSkew(technicalDetails = raw)

            lower.contains("invalid peer certificate") ||
                lower.contains("certificate") ||
                lower.contains("tls") ||
                lower.contains("ssl") ||
                lower.contains("handshake") -> AppError.TlsError(technicalDetails = raw)

            lower.contains("timed out") || lower.contains("timeout") -> AppError.Timeout(technicalDetails = raw)

            lower.contains("dns") ||
                lower.contains("failed to lookup") ||
                lower.contains("no address associated") ||
                lower.contains("name or service not known") ||
                lower.contains("nodename nor servname") ||
                lower.contains("network is unreachable") ||
                lower.contains("no route to host") ||
                lower.contains("temporary failure in name resolution") -> AppError.NoInternet(technicalDetails = raw)

            else -> AppError.ConnectionFailed(technicalDetails = raw)
        }
    }

    private fun classifyMessageFallback(message: String, raw: String): AppError {
        val lower = message.lowercase()
        return when {
            lower.contains("not valid yet") ||
                lower.contains("certificate expired") ||
                lower.contains("invalid peer certificate") ||
                lower.contains("dns") ||
                lower.contains("timed out") ||
                lower.contains("connection refused") ||
                lower.contains("network is unreachable") -> classifyNetworkReason(message, raw)
            lower.contains("sqlite") || lower.contains("disk full") || lower.contains("no space left") ->
                AppError.Storage(technicalDetails = raw)
            else -> AppError.Unknown(technicalDetails = raw)
        }
    }

    private fun cleanServerMessage(body: String?): String? {
        val trimmed = body?.trim().orEmpty()
        if (trimmed.isEmpty() || trimmed.startsWith("{") || trimmed.startsWith("<")) return null
        return trimmed.take(MAX_CLEAN_MESSAGE_LEN)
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

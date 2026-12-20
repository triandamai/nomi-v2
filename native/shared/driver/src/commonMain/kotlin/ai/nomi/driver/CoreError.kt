package ai.nomi.driver

import ai.nomi.core.AppError
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
enum class AuthErrorKind {
    @SerialName("invalid_credentials") InvalidCredentials,
    @SerialName("not_signed_in") NotSignedIn,
    @SerialName("expired") Expired,
    @SerialName("revoked") Revoked,
    @SerialName("verification_required") VerificationRequired,
    @SerialName("wrong_code") WrongCode,
    @SerialName("code_expired") CodeExpired,
    @SerialName("too_many_attempts") TooManyAttempts,
    @SerialName("rate_limited") RateLimited,
    @SerialName("signed_out_elsewhere") SignedOutElsewhere,
}

@Serializable
enum class NetworkErrorKind {
    @SerialName("offline") Offline,
    @SerialName("timeout") Timeout,
    @SerialName("connection_failed") ConnectionFailed,
    @SerialName("tls") Tls,
    @SerialName("clock_skew") ClockSkew,
}

@Serializable
enum class EngineLifecycleState {
    @SerialName("not_started") NotStarted,
    @SerialName("shut_down") ShutDown,
    @SerialName("account_closed") AccountClosed,
}

@Serializable
sealed interface CoreError {
    val userMessage: String

    @Serializable
    @SerialName("authentication_error")
    data class AuthenticationError(
        val kind: AuthErrorKind,
        @SerialName("user_message") override val userMessage: String,
        @SerialName("attempts_left") val attemptsLeft: Int? = null,
        @SerialName("retry_after_secs") val retryAfterSecs: Int? = null,
    ) : CoreError

    @Serializable
    @SerialName("network_error")
    data class NetworkError(
        val kind: NetworkErrorKind,
        val retryable: Boolean = true,
        @SerialName("user_message") override val userMessage: String,
        val detail: String? = null,
    ) : CoreError

    @Serializable
    @SerialName("validation_error")
    data class ValidationError(
        val field: String? = null,
        val code: String,
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("database_error")
    data class DatabaseError(
        val recoverable: Boolean = false,
        @SerialName("user_message") override val userMessage: String,
        val detail: String? = null,
    ) : CoreError

    @Serializable
    @SerialName("synchronization_error")
    data class SynchronizationError(
        val scope: String,
        val retryable: Boolean = true,
        @SerialName("user_message") override val userMessage: String,
        val detail: String? = null,
    ) : CoreError

    @Serializable
    @SerialName("not_found_error")
    data class NotFoundError(
        val resource: String,
        val id: String? = null,
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("conflict_error")
    data class ConflictError(
        val code: String,
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("storage_limit_error")
    data class StorageLimitError(
        @SerialName("max_bytes") val maxBytes: Long? = null,
        @SerialName("quota_exceeded") val quotaExceeded: Boolean = false,
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("permission_error")
    data class PermissionError(
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("rate_limit_error")
    data class RateLimitError(
        @SerialName("retry_after_secs") val retryAfterSecs: Int? = null,
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("engine_lifecycle_error")
    data class EngineLifecycleError(
        val state: EngineLifecycleState,
        @SerialName("user_message") override val userMessage: String,
    ) : CoreError

    @Serializable
    @SerialName("internal_error")
    data class InternalError(
        @SerialName("user_message") override val userMessage: String,
        val detail: String? = null,
    ) : CoreError
}

class CoreDriverException(
    val error: CoreError,
    val retryable: Boolean = false,
) : RuntimeException(error.userMessage)

fun CoreError.toAppError(): AppError = when (this) {
    is CoreError.AuthenticationError -> when (kind) {
        AuthErrorKind.SignedOutElsewhere -> AppError.SessionEnded()
        else -> AppError.Unauthorized(message = userMessage)
    }
    is CoreError.NetworkError -> when (kind) {
        NetworkErrorKind.ClockSkew -> AppError.DeviceClockSkew(technicalDetails = detail)
        NetworkErrorKind.Tls -> AppError.TlsError(technicalDetails = detail)
        NetworkErrorKind.Offline -> AppError.NoInternet(technicalDetails = detail)
        NetworkErrorKind.Timeout -> AppError.Timeout(technicalDetails = detail)
        NetworkErrorKind.ConnectionFailed -> AppError.ConnectionFailed(technicalDetails = detail)
    }
    is CoreError.PermissionError -> AppError.Forbidden()
    is CoreError.RateLimitError -> AppError.RateLimited()
    is CoreError.DatabaseError -> AppError.Storage(technicalDetails = detail)
    is CoreError.EngineLifecycleError -> AppError.SessionEnded()
    is CoreError.ValidationError -> AppError.ClientError(status = 0, message = userMessage)
    is CoreError.NotFoundError -> AppError.ClientError(status = 0, message = userMessage)
    is CoreError.ConflictError -> AppError.ClientError(status = 0, message = userMessage)
    is CoreError.StorageLimitError -> AppError.ClientError(status = 0, message = userMessage)
    is CoreError.SynchronizationError -> AppError.ConnectionFailed(technicalDetails = detail)
    is CoreError.InternalError -> AppError.Unknown(technicalDetails = detail)
}

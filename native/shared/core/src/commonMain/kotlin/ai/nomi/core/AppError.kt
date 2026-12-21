package ai.nomi.core

/** High-level error grouping used to pick the right icon and visual tone in the error bottom sheet. */
enum class AppErrorCategory {
    Clock,
    Security,
    Network,
    Auth,
    Server,
    Storage,
    Generic,
}

/**
 * Exhaustive, user-facing error model for the native app.
 * Every failure surfaced to the user is classified into one of these concrete cases with
 * plain-language copy, an actionable hint, a short diagnostic [code], and optional [technicalDetails].
 */
sealed interface AppError {
    val category: AppErrorCategory
    val code: String
    val title: String
    val message: String
    val hint: String
    val technicalDetails: String?

    /** TLS failed because the device's system clock is behind or ahead of the certificate validity window. */
    data class DeviceClockSkew(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Clock
        override val code = "TLS_CLOCK_SKEW"
        override val title = "Your device clock looks off"
        override val message = "Nomi couldn't verify a secure connection because your device's date and time don't match the current time."
        override val hint = "Turn on automatic date & time in your device Settings, then try again."
    }

    /** Any other TLS / SSL / certificate handshake failure (proxy, captive portal, untrusted cert). */
    data class TlsError(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Security
        override val code = "TLS_HANDSHAKE"
        override val title = "Couldn't establish a secure connection"
        override val message = "The secure connection to Nomi was interrupted or blocked by a certificate problem."
        override val hint = "Check if you're on a restricted Wi-Fi, VPN, or proxy, then try again."
    }

    /** DNS resolution failed or the device has no network route. */
    data class NoInternet(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Network
        override val code = "NETWORK_OFFLINE"
        override val title = "You appear to be offline"
        override val message = "Nomi couldn't reach the server. Your internet connection or DNS may be unavailable."
        override val hint = "Check your Wi-Fi or mobile data connection and try again."
    }

    /** Connection refused, reset, or dropped before a response arrived. */
    data class ConnectionFailed(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Network
        override val code = "NETWORK_CONNECT"
        override val title = "Couldn't reach Nomi right now"
        override val message = "The server didn't accept the connection or closed it unexpectedly."
        override val hint = "Wait a moment and try again."
    }

    /** Request or connection timed out. */
    data class Timeout(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Network
        override val code = "NETWORK_TIMEOUT"
        override val title = "The request took too long"
        override val message = "Nomi didn't respond in time over your current connection."
        override val hint = "Check your signal strength and try again."
    }

    /** Authentication rejected: invalid credentials or expired token. */
    data class Unauthorized(
        override val message: String = "Your credentials weren't accepted or your session expired.",
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Auth
        override val code = "AUTH_REQUIRED"
        override val title = "Authentication failed"
        override val hint = "Double-check your email and password, or sign in again."
    }

    /** Authenticated, but not permitted. */
    data class Forbidden(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Auth
        override val code = "ACCESS_DENIED"
        override val title = "Access denied"
        override val message = "Your account doesn't have permission to perform this action."
        override val hint = "Contact your workspace admin if you think this is a mistake."
    }

    /** Too many requests. */
    data class RateLimited(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Server
        override val code = "RATE_LIMITED"
        override val title = "Too many attempts"
        override val message = "You've made too many requests in a short time."
        override val hint = "Wait a minute before trying again."
    }

    /** Server-side failure or maintenance. */
    data class ServerError(
        val status: Int,
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Server
        override val code = "SERVICE_UNAVAILABLE"
        override val title = "Nomi is having trouble right now"
        override val message = if (status == 503) {
            "Nomi is temporarily unavailable or under maintenance."
        } else {
            "Something went wrong on our side. Please try again in a moment."
        }
        override val hint = "This is on our end. Please try again in a moment."
    }

    /** Request refused by the backend. */
    data class ClientError(
        val status: Int,
        override val message: String,
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Generic
        override val code = "REQUEST_REFUSED"
        override val title = "Couldn't complete request"
        override val hint = "Review your input and try again."
    }

    /** Signed out or account closed on this device. */
    data class SessionEnded(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Auth
        override val code = "SESSION_ENDED"
        override val title = "Your session ended"
        override val message = "You were signed out on this device."
        override val hint = "Sign in again to continue."
    }

    /** Server returned malformed or incompatible JSON/payload. */
    data class InvalidResponse(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Server
        override val code = "INVALID_RESPONSE"
        override val title = "Unexpected response from server"
        override val message = "Nomi sent data this version of the app couldn't read."
        override val hint = "Try again, or update the app if this keeps happening."
    }

    /** Realtime socket stayed disconnected after exhausting all automatic retry attempts. */
    data class RealtimeDisconnected(
        val attempts: Int = 10,
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Network
        override val code = "REALTIME_DISCONNECTED"
        override val title = "Live connection lost"
        override val message = "Couldn't reconnect to Nomi's live updates after $attempts attempts."
        override val hint = "Close and reopen the app to restore your live connection, and check that your internet connection is active."
    }

    /** Local SQLite / disk storage failure on device. */
    data class Storage(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Storage
        override val code = "LOCAL_STORAGE"
        override val title = "Local storage problem"
        override val message = "Nomi couldn't read or save data on this device."
        override val hint = "Check available storage space and restart the app."
    }

    /** Fallback for any other unclassified failure. */
    data class Unknown(
        override val technicalDetails: String? = null,
    ) : AppError {
        override val category = AppErrorCategory.Generic
        override val code = "UNKNOWN"
        override val title = "Something went wrong"
        override val message = "An unexpected error interrupted what you were doing."
        override val hint = "Try again. If this keeps happening, check the technical details below."
    }
}

/** One error queued for display in the overlay bottom sheet, with an optional retry callback. */
data class AppErrorEvent(
    val error: AppError,
    val onRetry: (() -> Unit)? = null,
)

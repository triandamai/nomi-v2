package ai.nomi.driver

import ai.nomi.sdk.classifyMessageError as ffiClassifyMessageError
import ai.nomi.sdk.normalizeApiUrl as ffiNormalizeApiUrl
import ai.nomi.sdk.shiftYearMonth as ffiShiftYearMonth
import ai.nomi.sdk.webUrlForApi as ffiWebUrlForApi

fun normalizeApiUrl(url: String, hostedApiUrl: String): String =
    ffiNormalizeApiUrl(url, hostedApiUrl)

fun webUrlForApi(apiUrl: String): String =
    ffiWebUrlForApi(apiUrl)

fun shiftYearMonth(month: String, deltaMonths: Int): String? =
    ffiShiftYearMonth(month, deltaMonths)

fun classifyMessageError(message: String): CoreError {
    val payloadJson = ffiClassifyMessageError(message)
    return runCatching {
        DriverJson.decodeFromString(CoreError.serializer(), payloadJson)
    }.getOrElse {
        CoreError.InternalError(userMessage = "Something went wrong. Please try again.")
    }
}

package ai.nomi.network

private const val MISSING_BACKEND_URL = "Set nomi.apiUrl (an https URL) in ~/.gradle/gradle.properties or pass -Pnomi.apiUrl=…"

fun requireBackendUrl(url: String): String {
    require(url.isNotBlank()) { MISSING_BACKEND_URL }
    return url
}

/**
 * Where the Nomi backend lives; the Rust engine builds every URL under [baseUrl]. The hosted API is always reached
 * over https, even when configured with http.
 */
class ApiConfig(rawBaseUrl: String) {
    val baseUrl: String = normalize(rawBaseUrl)

    /** The web app, for links people open in a browser (shared replies): the API's host without `api-`. */
    val webUrl: String = webOf(baseUrl)

    override fun equals(other: Any?): Boolean = other is ApiConfig && other.baseUrl == baseUrl

    override fun hashCode(): Int = baseUrl.hashCode()

    override fun toString(): String = "ApiConfig(baseUrl=$baseUrl)"

    companion object {
        fun webOf(apiUrl: String): String = ai.nomi.driver.webUrlForApi(apiUrl)

        fun normalize(url: String): String = ai.nomi.driver.normalizeApiUrl(url, HOSTED_API_URL)
    }
}

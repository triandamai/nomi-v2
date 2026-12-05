import org.gradle.api.GradleException
import org.gradle.api.Project
import org.gradle.api.provider.Provider

fun Project.nomiApiUrl(): Provider<String> =
    providers.gradleProperty("nomi.apiUrl")
        .orElse(providers.environmentVariable("NOMI_API_URL"))
        .orElse("")
        .map { it.trim() }

fun Project.requireHttpsApiUrl(): String = requireHttpsApiUrl(nomiApiUrl().get())

fun requireHttpsApiUrl(url: String): String {
    if (!url.startsWith("https://")) {
        throw GradleException("Set nomi.apiUrl (an https URL) in ~/.gradle/gradle.properties or pass -Pnomi.apiUrl=…")
    }
    return url
}

import org.gradle.api.GradleException
import org.gradle.api.Project
import org.gradle.api.provider.Provider
import java.util.Properties

fun Project.nomiApiUrl(): Provider<String> {
    val localProp = providers
        .fileContents(layout.settingsDirectory.file("local.properties"))
        .asText
        .map { text ->
            Properties().apply { load(text.reader()) }
                .getProperty("nomi.apiUrl")
                ?.trim()
                .orEmpty()
        }
        .filter { it.isNotEmpty() }

    return providers.gradleProperty("nomi.apiUrl")
        .map { it.trim() }
        .filter { it.isNotEmpty() }
        .orElse(providers.environmentVariable("NOMI_API_URL").map { it.trim() }.filter { it.isNotEmpty() })
        .orElse(localProp)
        .orElse("")
}

fun Project.requireHttpsApiUrl(): String = requireHttpsApiUrl(nomiApiUrl().get())

fun requireHttpsApiUrl(url: String): String {
    if (!url.startsWith("https://")) {
        throw GradleException("Set nomi.apiUrl (an https URL) in native/local.properties, ~/.gradle/gradle.properties, NOMI_API_URL, or pass -Pnomi.apiUrl=…")
    }
    return url
}

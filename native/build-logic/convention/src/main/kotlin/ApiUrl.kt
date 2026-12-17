import org.gradle.api.GradleException
import org.gradle.api.Project
import org.gradle.api.provider.Provider
import java.util.Properties

fun Project.nomiConfigProperty(gradleProp: String, envVar: String): Provider<String> {
    val localProp = providers
        .fileContents(layout.settingsDirectory.file("local.properties"))
        .asText
        .map { text ->
            Properties().apply { load(text.reader()) }
                .getProperty(gradleProp)
                ?.trim()
                .orEmpty()
        }
        .filter { it.isNotEmpty() }

    return providers.gradleProperty(gradleProp)
        .map { it.trim() }
        .filter { it.isNotEmpty() }
        .orElse(providers.environmentVariable(envVar).map { it.trim() }.filter { it.isNotEmpty() })
        .orElse(localProp)
        .orElse("")
}

fun Project.nomiApiUrl(): Provider<String> = nomiConfigProperty("nomi.apiUrl", "NOMI_API_URL")

fun Project.requireHttpsApiUrl(): String = requireHttpsApiUrl(nomiApiUrl().get())

fun requireHttpsApiUrl(url: String): String {
    if (!url.startsWith("https://")) {
        throw GradleException("Set nomi.apiUrl (an https URL) in native/local.properties, ~/.gradle/gradle.properties, NOMI_API_URL, or pass -Pnomi.apiUrl=…")
    }
    return url
}

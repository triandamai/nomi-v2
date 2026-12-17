plugins {
    alias(libs.plugins.nomi.kmp.library)
    alias(libs.plugins.kotlin.serialization)
}

val hostedApiUrl: Provider<String> = nomiApiUrl()
val googleWebClientId: Provider<String> = nomiConfigProperty("nomi.googleWebClientId", "NOMI_GOOGLE_WEB_CLIENT_ID")
val googleDesktopClientId: Provider<String> = nomiConfigProperty("nomi.googleDesktopClientId", "NOMI_GOOGLE_DESKTOP_CLIENT_ID")
val googleDesktopClientSecret: Provider<String> = nomiConfigProperty("nomi.googleDesktopClientSecret", "NOMI_GOOGLE_DESKTOP_CLIENT_SECRET")

val generateHostedApi = tasks.register("generateHostedApi") {
    val url = hostedApiUrl
    val webClientId = googleWebClientId
    val desktopClientId = googleDesktopClientId
    val desktopClientSecret = googleDesktopClientSecret
    val outDir = layout.buildDirectory.dir("generated/hostedApi/commonMain/kotlin")
    inputs.property("url", url)
    inputs.property("webClientId", webClientId)
    inputs.property("desktopClientId", desktopClientId)
    inputs.property("desktopClientSecret", desktopClientSecret)
    outputs.dir(outDir)
    doLast {
        val value = url.get()
        require(value.isEmpty() || value.startsWith("https://") || value.startsWith("http://")) { "nomi.apiUrl must be an http(s) URL, got \"$value\"" }
        fun escape(s: String) = s.replace("\\", "\\\\").replace("\"", "\\\"")
        val file = outDir.get().file("ai/nomi/network/HostedApi.kt").asFile
        file.parentFile.mkdirs()
        file.writeText(
            "package ai.nomi.network\n\n" +
                "/** The backend the apps use unless a build overrides it. */\n" +
                "const val HOSTED_API_URL = \"${escape(value)}\"\n\n" +
                "/** Build-time Google Web OAuth Client ID (Android Credential Manager serverClientId). */\n" +
                "const val GOOGLE_WEB_CLIENT_ID = \"${escape(webClientId.get())}\"\n\n" +
                "/** Build-time Google Desktop OAuth Client ID (localhost loopback OAuth). */\n" +
                "const val GOOGLE_DESKTOP_CLIENT_ID = \"${escape(desktopClientId.get())}\"\n\n" +
                "/** Optional Google Desktop OAuth Client Secret (if required by the Google OAuth client). */\n" +
                "const val GOOGLE_DESKTOP_CLIENT_SECRET = \"${escape(desktopClientSecret.get())}\"\n",
        )
    }
}

tasks.register("printApiUrl") {
    val url = hostedApiUrl
    doLast { println(url.get()) }
}

kotlin {
    sourceSets {
        commonMain {
            kotlin.srcDir(generateHostedApi)
        }
        commonMain.dependencies {
            api(projects.shared.core)
            implementation(projects.shared.sdk)
            api(libs.serialization.json)
            implementation(libs.coroutines.core)
        }
        commonTest.dependencies {
            implementation(libs.coroutines.test)
        }
        androidMain.dependencies {
            implementation(libs.tink.android)
            implementation(libs.datastore.preferences)
        }
        val desktopMain by getting {
            dependencies {
                implementation(libs.java.keyring)
            }
        }
        val desktopTest by getting {
            dependencies {
                implementation(kotlin("test"))
            }
        }
    }
}

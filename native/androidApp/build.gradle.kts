plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.compose.compiler)
}

val hostedBackendUrl: String = nomiApiUrl().get()

/** Release builds must talk to an https backend. */
val releaseApiUrl: String = providers.gradleProperty("nomi.apiUrl.release").orNull?.takeIf { it.isNotBlank() }?.trim() ?: hostedBackendUrl

/** Task names that build the release variant (explicitly, or as part of `assemble` / `build` / `bundle`). */
val releaseTaskRequested = gradle.startParameter.taskNames.any { requested ->
    val name = requested.substringAfterLast(':')
    name.contains("Release", ignoreCase = true) || name in setOf("assemble", "build", "bundle")
}
if (releaseTaskRequested) requireHttpsApiUrl(releaseApiUrl)

/** The Android libraries :shared:sdk builds; JNA loads `libnomi_sdk.so` from the APK. */
val rustJniLibs = rootDir.resolve("shared/sdk/build/generated/uniffi/jniLibs")

android {
    namespace = "ai.nomi.app.android"
    compileSdk = libs.versions.android.compileSdk.get().toInt()

    defaultConfig {
        applicationId = "ai.nomi.app"
        minSdk = libs.versions.android.minSdk.get().toInt()
        targetSdk = libs.versions.android.targetSdk.get().toInt()
        versionCode = providers.gradleProperty("nomi.versionCode").get().toInt()
        versionName = providers.gradleProperty("nomi.versionName").get()
        // The ABIs :shared:sdk builds the Rust engine for; a device without one can't run the app.
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }

    val releaseKeystorePath = System.getenv("ANDROID_KEYSTORE_PATH")?.takeIf { it.isNotBlank() }
    val releaseKeystorePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")?.takeIf { it.isNotBlank() }
    val releaseKeyAlias = System.getenv("ANDROID_KEY_ALIAS")?.takeIf { it.isNotBlank() }
    val releaseKeyPassword = System.getenv("ANDROID_KEY_PASSWORD")?.takeIf { it.isNotBlank() }
    val hasReleaseSigning = releaseKeystorePath != null &&
        releaseKeystorePassword != null &&
        releaseKeyAlias != null &&
        releaseKeyPassword != null

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = file(releaseKeystorePath)
                storePassword = releaseKeystorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        debug {
            buildConfigField("String", "NOMI_API_URL", "\"${providers.gradleProperty("nomi.apiUrl.debug").getOrElse(hostedBackendUrl)}\"")
        }
        // Checked above: a release task without an https backend fails at configuration time.
        release {
            signingConfig = if (hasReleaseSigning) {
                signingConfigs.getByName("release")
            } else {
                signingConfigs.getByName("debug")
            }
            buildConfigField("String", "NOMI_API_URL", "\"$releaseApiUrl\"")
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    // The Rust engine (native/rust/crates/nomi-sdk), built for each ABI by :shared:sdk:cargoBuildAndroid.
    sourceSets.getByName("main").jniLibs.directories.add(rustJniLibs.path)

    compileOptions {
        val javaVersion = JavaVersion.toVersion(libs.versions.jvm.toolchain.get())
        sourceCompatibility = javaVersion
        targetCompatibility = javaVersion
    }
}

tasks.matching { it.name.startsWith("merge") && it.name.endsWith("JniLibFolders") }.configureEach {
    dependsOn(":shared:sdk:cargoBuildAndroid")
}

kotlin {
    jvmToolchain(libs.versions.jvm.toolchain.get().toInt())
}

dependencies {
    implementation(projects.shared.app)
    implementation(libs.androidx.activity.compose)
    implementation(libs.lifecycle.runtime.compose)
    implementation(libs.lifecycle.viewmodel.compose)
    implementation(libs.koin.android)
}

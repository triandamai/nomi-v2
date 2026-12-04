plugins {
    alias(libs.plugins.nomi.kmp.compose)
}

// The composer's files, shared by the chat and Home's ask card: the system's file picker, each file's upload, and the chips.
kotlin {
    sourceSets.commonMain.dependencies {
        implementation(projects.shared.core)
        implementation(projects.shared.designsystem)
        api(projects.shared.data)
        implementation(libs.coroutines.core)
    }
    sourceSets.androidMain.dependencies {
        // The system's document picker (ActivityResult).
        implementation(libs.androidx.activity.compose)
    }
    sourceSets.named("desktopTest").configure {
        dependencies {
            implementation(compose.desktop.currentOs)
            implementation(libs.junit4)
            implementation(libs.coroutines.test)
        }
    }
}

compose.resources {
    packageOfResClass = "ai.nomi.feature.files.resources"
    // The Res class comes from the design system's resources library, which these modules only get through it.
    generateResClass = always
}

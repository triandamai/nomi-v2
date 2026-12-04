plugins {
    alias(libs.plugins.nomi.kmp.compose)
}

kotlin {
    sourceSets.commonMain.dependencies {
        implementation(projects.shared.core)
        implementation(projects.shared.designsystem)
        implementation(projects.shared.data)
        implementation(projects.shared.feature.files)
        implementation(libs.lifecycle.viewmodel.compose)
        implementation(libs.lifecycle.runtime.compose)
        implementation(libs.coroutines.core)
        implementation(libs.datetime)
        implementation(libs.serialization.json)
    }
    sourceSets.named("desktopTest").configure {
        dependencies {
            implementation(compose.desktop.currentOs)
            implementation(compose.desktop.uiTestJUnit4)
            implementation(libs.junit4)
            implementation(libs.coroutines.test)
        }
    }
}

compose.resources {
    packageOfResClass = "ai.nomi.feature.chat.resources"
    // The Res class comes from the design system's resources library, which these modules only get through it.
    generateResClass = always
}

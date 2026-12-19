rootProject.name = "nomi"

enableFeaturePreview("TYPESAFE_PROJECT_ACCESSORS")

pluginManagement {
    includeBuild("build-logic")
    repositories {
        google {
            mavenContent {
                includeGroupAndSubgroups("androidx")
                includeGroupAndSubgroups("com.android")
                includeGroupAndSubgroups("com.google")
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google {
            mavenContent {
                includeGroupAndSubgroups("androidx")
                includeGroupAndSubgroups("com.android")
                includeGroupAndSubgroups("com.google")
            }
        }
        mavenCentral()
    }
}

include(
    ":shared:core",
    ":shared:sdk",
    ":shared:driver",
    ":shared:designsystem",
    ":shared:network",
    ":shared:data",
    ":shared:feature:auth",
    ":shared:feature:home",
    ":shared:feature:chats",
    ":shared:feature:chat",
    ":shared:feature:files",
    ":shared:feature:notifications",
    ":shared:feature:settings",
    ":shared:companion",
    ":shared:app",
    ":androidApp",
    ":desktopApp",
)

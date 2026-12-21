package ai.nomi.app

import java.io.File
import kotlin.test.Test
import kotlin.test.assertTrue

class ArchitectureBoundaryTest {
    private val nativeRoot: File by lazy {
        val cwd = File(System.getProperty("user.dir")).canonicalFile
        generateSequence(cwd) { it.parentFile }
            .firstOrNull { File(it, "settings.gradle.kts").exists() && File(it, "shared/driver/build.gradle.kts").exists() }
            ?: error("Could not locate native root from $cwd")
    }

    @Test
    fun noSdkOrApiExceptionLeaksOutsideDriverAndSdk() {
        val forbidden = listOf(
            "ai.nomi.sdk.",
            "nomi_sdk.cinterop.",
            "ApiException",
        )
        val roots = listOf("shared", "androidApp", "desktopApp")
            .map { File(nativeRoot, it) }
            .filter { it.exists() }

        val violations = mutableListOf<String>()
        for (root in roots) {
            root.walkTopDown()
                .onEnter { dir -> dir.name != "build" }
                .filter { it.isFile && it.extension == "kt" }
                .forEach { file ->
                    val rel = file.relativeTo(nativeRoot).invariantSeparatorsPath
                    if (rel.startsWith("shared/sdk/") || rel.startsWith("shared/driver/")) return@forEach
                    if (rel.endsWith("/ArchitectureBoundaryTest.kt")) return@forEach
                    file.readLines().forEachIndexed { idx, line ->
                        for (token in forbidden) {
                            if (line.contains(token)) {
                                violations += "$rel:${idx + 1} references $token"
                            }
                        }
                    }
                }
        }
        assertTrue(violations.isEmpty(), "Architecture boundary violations:\n${violations.joinToString("\n")}")
    }

    @Test
    fun onlyDriverModuleDependsOnSharedSdk() {
        val violations = mutableListOf<String>()
        nativeRoot.walkTopDown()
            .onEnter { dir -> dir.name != "build" && dir.name != ".gradle" && dir.name != "target" }
            .filter { it.isFile && it.name == "build.gradle.kts" }
            .forEach { file ->
                val rel = file.relativeTo(nativeRoot).invariantSeparatorsPath
                if (rel == "shared/driver/build.gradle.kts") return@forEach
                file.readLines().forEachIndexed { idx, line ->
                    if (line.contains("projects.shared.sdk")) {
                        violations += "$rel:${idx + 1} depends on projects.shared.sdk"
                    }
                }
            }
        assertTrue(violations.isEmpty(), "Gradle SDK boundary violations:\n${violations.joinToString("\n")}")
    }

    @Test
    fun noRawHttpStatusCodesInUserFacingKotlinSources() {
        val httpCodeRegex = Regex("""HTTP[ _]\d{3}""")
        val roots = listOf("shared", "androidApp", "desktopApp")
            .map { File(nativeRoot, it) }
            .filter { it.exists() }

        val violations = mutableListOf<String>()
        for (root in roots) {
            root.walkTopDown()
                .onEnter { dir -> dir.name != "build" }
                .filter { it.isFile && it.extension == "kt" }
                .forEach { file ->
                    val rel = file.relativeTo(nativeRoot).invariantSeparatorsPath
                    if (rel.contains("/src/commonTest/") || rel.contains("/src/desktopTest/") || rel.contains("/src/androidHostTest/") || rel.contains("/src/iosTest/")) {
                        return@forEach
                    }
                    file.readLines().forEachIndexed { idx, line ->
                        val match = httpCodeRegex.find(line)
                        if (match != null) {
                            violations += "$rel:${idx + 1} contains raw HTTP status ${match.value}"
                        }
                    }
                }
        }
        assertTrue(violations.isEmpty(), "Raw HTTP status leaks:\n${violations.joinToString("\n")}")
    }
}

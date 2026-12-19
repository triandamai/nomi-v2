package ai.nomi.driver

import ai.nomi.sdk.PlatformSecretStore
import com.github.javakeyring.Keyring
import com.github.javakeyring.PasswordAccessException
import kotlinx.serialization.builtins.MapSerializer
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.json.Json
import java.io.File
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import java.nio.file.attribute.PosixFilePermission
import java.nio.file.attribute.PosixFilePermissions

private const val KEYRING_SERVICE = "ai.nomi.app.tokens"
private const val PROBE_ACCOUNT = "availability-probe"
private const val PROBE_VALUE = "ok"
private const val FALLBACK_FILE_NAME = "secrets.json"
private const val TEMP_SUFFIX = ".tmp"
private val OWNER_ONLY = setOf(PosixFilePermission.OWNER_READ, PosixFilePermission.OWNER_WRITE)
private val MAP_SERIALIZER = MapSerializer(String.serializer(), String.serializer())

internal interface DesktopSecretBackend {
    fun get(service: String, account: String): String?
    fun set(service: String, account: String, secret: String)
    fun delete(service: String, account: String)
}

private class JavaKeyringBackend(private val keyring: Keyring) : DesktopSecretBackend {
    override fun get(service: String, account: String): String? =
        try {
            keyring.getPassword(service, account)
        } catch (_: PasswordAccessException) {
            null
        }

    override fun set(service: String, account: String, secret: String) {
        keyring.setPassword(service, account, secret)
    }

    override fun delete(service: String, account: String) {
        try {
            keyring.deletePassword(service, account)
        } catch (_: PasswordAccessException) {
        }
    }
}

private fun openJavaKeyring(): DesktopSecretBackend? = try {
    val backend = JavaKeyringBackend(Keyring.create())
    backend.set(KEYRING_SERVICE, PROBE_ACCOUNT, PROBE_VALUE)
    check(backend.get(KEYRING_SERVICE, PROBE_ACCOUNT) == PROBE_VALUE)
    backend.delete(KEYRING_SERVICE, PROBE_ACCOUNT)
    backend
} catch (e: Exception) {
    System.err.println("Nomi: no usable OS keyring (${e::class.simpleName}); storing secrets in a private file")
    null
}

/**
 * Synchronous OS keyring secret store with an atomic 0600 POSIX file fallback so Rust's
 * CredentialStore callbacks never block on coroutines.
 */
internal class DesktopPlatformSecretStore internal constructor(
    private val dataDir: File,
    private val backendProvider: () -> DesktopSecretBackend? = ::openJavaKeyring,
) : PlatformSecretStore {
    private val fallbackFile: File get() = File(dataDir, FALLBACK_FILE_NAME)
    private val backend: DesktopSecretBackend? by lazy(backendProvider)

    @Synchronized
    override fun readSecret(key: String): String? {
        val fromKeyring = backend?.let { b ->
            try {
                b.get(KEYRING_SERVICE, key)
            } catch (e: Exception) {
                warn(e)
                null
            }
        }
        return fromKeyring ?: readFallbackMap()[key]
    }

    @Synchronized
    override fun writeSecret(key: String, value: String) {
        val savedInKeyring = backend?.let { b ->
            try {
                b.set(KEYRING_SERVICE, key, value)
                true
            } catch (e: Exception) {
                warn(e)
                runCatching { b.delete(KEYRING_SERVICE, key) }
                false
            }
        } ?: false

        val fallback = readFallbackMap().toMutableMap()
        if (savedInKeyring) {
            if (fallback.remove(key) != null) {
                writeFallbackMap(fallback)
            }
        } else {
            fallback[key] = value
            writeFallbackMap(fallback)
        }
    }

    @Synchronized
    override fun deleteSecret(key: String) {
        backend?.let { b ->
            try {
                b.delete(KEYRING_SERVICE, key)
            } catch (e: Exception) {
                warn(e)
            }
        }
        val fallback = readFallbackMap().toMutableMap()
        if (fallback.remove(key) != null) {
            writeFallbackMap(fallback)
        }
    }

    private fun readFallbackMap(): Map<String, String> =
        if (!fallbackFile.isFile) {
            emptyMap()
        } else {
            runCatching {
                Json.decodeFromString(MAP_SERIALIZER, fallbackFile.readText())
            }.getOrDefault(emptyMap())
        }

    private fun writeFallbackMap(map: Map<String, String>) {
        if (map.isEmpty()) {
            fallbackFile.delete()
            return
        }
        dataDir.mkdirs()
        val temp = try {
            Files.createTempFile(
                dataDir.toPath(),
                FALLBACK_FILE_NAME,
                TEMP_SUFFIX,
                PosixFilePermissions.asFileAttribute(OWNER_ONLY),
            ).toFile()
        } catch (_: UnsupportedOperationException) {
            Files.createTempFile(dataDir.toPath(), FALLBACK_FILE_NAME, TEMP_SUFFIX).toFile()
        }
        try {
            temp.writeText(Json.encodeToString(MAP_SERIALIZER, map))
            Files.move(
                temp.toPath(),
                fallbackFile.toPath(),
                StandardCopyOption.ATOMIC_MOVE,
                StandardCopyOption.REPLACE_EXISTING,
            )
        } finally {
            temp.delete()
        }
    }

    private fun warn(e: Exception) {
        System.err.println("Nomi: keyring call failed (${e::class.simpleName}); using private file")
    }
}

fun defaultDesktopDataDir(
    osName: String = System.getProperty("os.name"),
    env: Map<String, String> = System.getenv(),
    home: String = System.getProperty("user.home"),
): File = when {
    osName.startsWith("Mac", ignoreCase = true) -> File(home, "Library/Application Support/Nomi")
    osName.startsWith("Windows", ignoreCase = true) -> File(env["APPDATA"] ?: File(home, "AppData/Roaming").path, "Nomi")
    else -> File(env["XDG_DATA_HOME"]?.takeIf { it.isNotBlank() } ?: File(home, ".local/share").path, "nomi")
}

fun createDesktopChatCoreDriver(
    baseUrl: String,
    dataDir: String = defaultDesktopDataDir().absolutePath,
    logLevel: String = "info",
    eventBufferCapacity: Int = 256,
): ChatCoreDriver = createUniffiChatCoreDriver(
    config = DriverConfig(
        baseUrl = baseUrl,
        dataDir = dataDir,
        logLevel = logLevel,
        eventBufferCapacity = eventBufferCapacity,
    ),
    secretStore = DesktopPlatformSecretStore(File(dataDir)),
)

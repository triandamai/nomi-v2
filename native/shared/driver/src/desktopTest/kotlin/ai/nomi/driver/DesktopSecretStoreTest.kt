package ai.nomi.driver

import java.nio.file.Files
import java.nio.file.attribute.PosixFilePermission
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

class DesktopSecretStoreTest {
    private class MemoryKeyring : DesktopSecretBackend {
        val values = mutableMapOf<String, String>()
        var fail = false

        override fun get(service: String, account: String): String? {
            if (fail) error("keyring down")
            return values["$service/$account"]
        }

        override fun set(service: String, account: String, secret: String) {
            if (fail) error("keyring down")
            values["$service/$account"] = secret
        }

        override fun delete(service: String, account: String) {
            if (fail) error("keyring down")
            values.remove("$service/$account")
        }
    }

    @Test
    fun storesReadsAndDeletesInKeyring() {
        val dir = Files.createTempDirectory("nomi-secret-keyring").toFile()
        try {
            val keyring = MemoryKeyring()
            val store = DesktopPlatformSecretStore(dir) { keyring }
            assertNull(store.readSecret("nomi.access_token"))
            store.writeSecret("nomi.access_token", "tok-123")
            assertEquals("tok-123", store.readSecret("nomi.access_token"))
            store.deleteSecret("nomi.access_token")
            assertNull(store.readSecret("nomi.access_token"))
        } finally {
            dir.deleteRecursively()
        }
    }

    @Test
    fun fallsBackToOwnerOnlyFileWhenKeyringUnavailable() {
        val dir = Files.createTempDirectory("nomi-secret-file").toFile()
        try {
            val store = DesktopPlatformSecretStore(dir) { null }
            store.writeSecret("nomi.access_token", "fallback-tok")
            assertEquals("fallback-tok", store.readSecret("nomi.access_token"))
            val fallback = dir.resolve("secrets.json")
            assertTrue(fallback.isFile)
            val perms = runCatching { Files.getPosixFilePermissions(fallback.toPath()) }.getOrNull()
            if (perms != null) {
                assertEquals(
                    setOf(PosixFilePermission.OWNER_READ, PosixFilePermission.OWNER_WRITE),
                    perms,
                )
            }
            store.deleteSecret("nomi.access_token")
            assertNull(store.readSecret("nomi.access_token"))
        } finally {
            dir.deleteRecursively()
        }
    }
}

package ai.nomi.app

import ai.nomi.network.HOSTED_API_URL
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

class PlatformDesktopTest {
    @Test
    fun defaultDesktopApiUrlUsesHttpsWhenOneIsConfigured() {
        assertEquals(HOSTED_API_URL, DEFAULT_DESKTOP_API_URL)
        assertTrue(DEFAULT_DESKTOP_API_URL.isEmpty() || DEFAULT_DESKTOP_API_URL.startsWith("https://"))
    }

    @Test
    fun desktopApiUrlFallsBackToTheHostedUrl() {
        val originalProp = System.getProperty(API_URL_PROPERTY)
        try {
            System.clearProperty(API_URL_PROPERTY)
            if (System.getenv(API_URL_ENV).isNullOrBlank()) assertEquals(HOSTED_API_URL, desktopApiUrl())
        } finally {
            if (originalProp != null) {
                System.setProperty(API_URL_PROPERTY, originalProp)
            }
        }
    }

    @Test
    fun aBlankBackendUrlStopsTheDesktopModule() {
        assertFailsWith<IllegalArgumentException> { desktopPlatformModule("") }
    }
}

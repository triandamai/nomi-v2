package ai.nomi.network

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class RequireBackendUrlTest {
    @Test
    fun rejectsBlankBackendUrl() {
        assertFailsWith<IllegalArgumentException> { requireBackendUrl("") }
        assertFailsWith<IllegalArgumentException> { requireBackendUrl("   ") }
        assertEquals("https://api.example.com", requireBackendUrl("https://api.example.com"))
    }
}

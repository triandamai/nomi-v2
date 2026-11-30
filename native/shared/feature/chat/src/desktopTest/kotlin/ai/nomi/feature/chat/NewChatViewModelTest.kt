package ai.nomi.feature.chat

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull

private const val NEW_ID = "s-new"
private const val DRAFT = "Plan my Saturday"

/** Stands in for the two repositories: what the model asked of them, in order. */
private class Calls {
    val log = mutableListOf<String>()
    var createFails = false
    var sendFails = false
    var gate: CompletableDeferred<Unit>? = null

    suspend fun create(): String {
        log += "create"
        gate?.await()
        if (createFails) error("offline")
        return NEW_ID
    }

    suspend fun send(sessionId: String, text: String) {
        log += "send $sessionId $text"
        if (sendFails) error("offline")
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class NewChatViewModelTest {
    @BeforeTest
    fun setUp() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @AfterTest
    fun tearDown() = Dispatchers.resetMain()

    private fun model(calls: Calls) = NewChatViewModel(calls::create, calls::send)

    @Test
    fun startCreatesThenSends() = runTest {
        val calls = Calls()
        val model = model(calls)
        var started: String? = null
        model.onDraftChange("  $DRAFT  ")

        model.start { started = it }

        assertEquals(listOf("create", "send $NEW_ID $DRAFT"), calls.log)
        assertEquals(NEW_ID, started)
        assertEquals("", model.draft.value)
        assertEquals(false, model.busy.value)
    }

    @Test
    fun blankDraftDoesNothing() = runTest {
        val calls = Calls()
        val model = model(calls)
        var started: String? = null
        model.onDraftChange("   ")

        model.start { started = it }

        assertEquals(emptyList(), calls.log)
        assertNull(started)
    }

    @Test
    fun doubleStartCreatesOnce() = runTest {
        val calls = Calls().apply { gate = CompletableDeferred() }
        val model = model(calls)
        model.onDraftChange(DRAFT)

        model.start {}
        assertEquals(true, model.busy.value)
        model.start {}
        calls.gate!!.complete(Unit)

        assertEquals(listOf("create", "send $NEW_ID $DRAFT"), calls.log)
    }

    @Test
    fun createFailureShowsError() = runTest {
        val calls = Calls().apply { createFails = true }
        val model = model(calls)
        var started: String? = null
        model.onDraftChange(DRAFT)

        model.start { started = it }

        assertNotNull(model.error.value)
        assertEquals(DRAFT, model.draft.value)
        assertEquals(false, model.busy.value)
        assertNull(started)
        model.onDraftChange("$DRAFT!")
        assertNull(model.error.value)
    }

    @Test
    fun sendFailureKeepsDraftAndRetriesSameChat() = runTest {
        val calls = Calls().apply { sendFails = true }
        val model = model(calls)
        var started: String? = null
        model.onDraftChange(DRAFT)

        model.start { started = it }

        assertEquals(listOf("create", "send $NEW_ID $DRAFT"), calls.log)
        assertNull(started)
        assertNotNull(model.error.value)
        assertEquals(DRAFT, model.draft.value)
        assertEquals(false, model.busy.value)

        calls.sendFails = false
        model.start { started = it }

        assertEquals(listOf("create", "send $NEW_ID $DRAFT", "send $NEW_ID $DRAFT"), calls.log)
        assertEquals(NEW_ID, started)
        assertEquals("", model.draft.value)
    }
}

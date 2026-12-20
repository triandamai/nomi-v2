package ai.nomi.feature.chat

import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.ModelsSnapshot
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import androidx.lifecycle.ViewModelStore
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.Json
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val NEW_ID = "s-new"
private const val DRAFT = "Plan my Saturday"

@OptIn(ExperimentalCoroutinesApi::class)
class NewChatViewModelTest {
    private val viewModelStore = ViewModelStore()

    @BeforeTest
    fun setUp() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @AfterTest
    fun tearDown() {
        viewModelStore.clear()
        Dispatchers.resetMain()
    }

    private fun driver(
        createFails: () -> Boolean = { false },
        sendFails: () -> Boolean = { false },
        gate: CompletableDeferred<Unit>? = null,
    ): FakeChatCoreDriver = FakeChatCoreDriver().apply {
        onCommand { cmd ->
            when (cmd) {
                is CoreCommand.CreateChat -> {
                    gate?.await()
                    if (createFails()) {
                        throw CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline"))
                    }
                    CommandResultData.Created(id = NEW_ID)
                }
                is CoreCommand.SendMessage -> {
                    if (sendFails()) {
                        throw CoreDriverException(CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline"))
                    }
                    CommandResultData.Queued(localId = "local-1", outboxId = "outbox-1")
                }
                else -> null
            }
        }
    }

    private fun model(driver: FakeChatCoreDriver): NewChatViewModel =
        NewChatViewModel(driver = driver).also { viewModelStore.put("new-chat-${viewModelStore.keys().size}", it) }

    @Test
    fun startCreatesThenSends() = runTest {
        val fake = driver()
        val model = model(fake)
        var started: String? = null
        model.onDraftChange("  $DRAFT  ")

        model.start { started = it }

        assertEquals(
            listOf(
                CoreCommand.CreateChat(modelId = null),
                CoreCommand.SendMessage(sessionId = NEW_ID, text = DRAFT, modelId = null),
            ),
            fake.executedCommands,
        )
        assertEquals(NEW_ID, started)
        assertEquals("", model.draft.value)
        assertEquals(false, model.busy.value)
    }

    @Test
    fun blankDraftDoesNothing() = runTest {
        val fake = driver()
        val model = model(fake)
        var started: String? = null
        model.onDraftChange("   ")

        model.start { started = it }

        assertEquals(emptyList(), fake.executedCommands)
        assertNull(started)
    }

    @Test
    fun doubleStartCreatesOnce() = runTest {
        val gate = CompletableDeferred<Unit>()
        val fake = driver(gate = gate)
        val model = model(fake)
        model.onDraftChange(DRAFT)

        model.start {}
        assertEquals(true, model.busy.value)
        model.start {}
        gate.complete(Unit)

        assertEquals(
            listOf(
                CoreCommand.CreateChat(modelId = null),
                CoreCommand.SendMessage(sessionId = NEW_ID, text = DRAFT, modelId = null),
            ),
            fake.executedCommands,
        )
    }

    @Test
    fun createFailureShowsError() = runTest {
        val fake = driver(createFails = { true })
        val model = model(fake)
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
        var failSend = true
        val fake = driver(sendFails = { failSend })
        val model = model(fake)
        var started: String? = null
        model.onDraftChange(DRAFT)

        model.start { started = it }

        assertEquals(
            listOf(
                CoreCommand.CreateChat(modelId = null),
                CoreCommand.SendMessage(sessionId = NEW_ID, text = DRAFT, modelId = null),
            ),
            fake.executedCommands,
        )
        assertNull(started)
        assertNotNull(model.error.value)
        assertEquals(DRAFT, model.draft.value)
        assertEquals(false, model.busy.value)

        failSend = false
        model.start { started = it }

        assertEquals(
            listOf(
                CoreCommand.CreateChat(modelId = null),
                CoreCommand.SendMessage(sessionId = NEW_ID, text = DRAFT, modelId = null),
                CoreCommand.SendMessage(sessionId = NEW_ID, text = DRAFT, modelId = null),
            ),
            fake.executedCommands,
        )
        assertEquals(NEW_ID, started)
        assertEquals("", model.draft.value)
    }

    @Test
    fun modelsSnapshotPopulatesMenuAndSelectModelDispatchesSetDefaultModel() = runTest {
        val overviewJson = Json.parseToJsonElement(
            """
            {
              "options": {
                "current": { "key": "nomi:fast", "label": "Nomi Fast" },
                "groups": [
                  {
                    "id": "g1",
                    "source": "admin",
                    "label": "Nomi",
                    "models": [
                      { "key": "nomi:fast", "label": "Nomi Fast", "enabled": true, "locked": false },
                      { "key": "nomi:pro", "label": "Nomi Pro", "enabled": true, "locked": false }
                    ]
                  }
                ]
              }
            }
            """.trimIndent(),
        )
        val fake = driver()
        fake.setSnapshotProvider { query, _ ->
            when (query) {
                SnapshotQuery.Models -> SnapshotData.Models(ModelsSnapshot(overview = overviewJson))
                else -> SnapshotData.Models(ModelsSnapshot())
            }
        }
        val model = model(fake)

        assertEquals("Nomi Fast", model.modelLabel.value)
        assertEquals(1, model.models.value.size)

        model.selectModel("nomi:pro")

        assertEquals("Nomi Pro", model.modelLabel.value)
        assertTrue(fake.executedCommands.contains(CoreCommand.SetDefaultModel("nomi:pro")))

        model.onDraftChange(DRAFT)
        var started: String? = null
        model.start { started = it }

        assertEquals(NEW_ID, started)
        assertTrue(fake.executedCommands.contains(CoreCommand.CreateChat(modelId = "nomi:pro")))
        assertTrue(fake.executedCommands.contains(CoreCommand.SendMessage(sessionId = NEW_ID, text = DRAFT, modelId = "nomi:pro")))
    }
}

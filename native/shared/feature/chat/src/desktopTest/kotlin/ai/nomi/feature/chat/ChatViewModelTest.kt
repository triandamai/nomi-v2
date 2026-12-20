package ai.nomi.feature.chat

import ai.nomi.driver.ChatSnapshot
import ai.nomi.driver.ChatsSnapshot
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.MessageDeliveryStatus
import ai.nomi.driver.ModelsSnapshot
import ai.nomi.driver.ProjectedMessage
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import androidx.lifecycle.ViewModelStore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue
import ai.nomi.driver.RegenerateStyle as DriverRegenerateStyle

private const val SESSION_ID = "s-chat-1"

@OptIn(ExperimentalCoroutinesApi::class)
class ChatViewModelTest {
    private val viewModelStore = ViewModelStore()

    @BeforeTest
    fun setUp() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @AfterTest
    fun tearDown() {
        viewModelStore.clear()
        Dispatchers.resetMain()
    }

    private fun createDriver(
        chatSnapshot: () -> ChatSnapshot = { ChatSnapshot(sessionId = SESSION_ID) },
        chatsSnapshot: () -> ChatsSnapshot = { ChatsSnapshot(filter = SessionQueryFilter.All) },
        modelsSnapshot: () -> ModelsSnapshot = { ModelsSnapshot() },
    ): FakeChatCoreDriver = FakeChatCoreDriver().apply {
        setSnapshotProvider { query, _ ->
            when (query) {
                is SnapshotQuery.Chat -> SnapshotData.Chat(chatSnapshot())
                is SnapshotQuery.Chats -> SnapshotData.Chats(chatsSnapshot())
                SnapshotQuery.Models -> SnapshotData.Models(modelsSnapshot())
                else -> SnapshotData.Chat(ChatSnapshot(sessionId = SESSION_ID))
            }
        }
    }

    private fun createViewModel(driver: FakeChatCoreDriver): ChatViewModel =
        ChatViewModel(sessionId = SESSION_ID, driver = driver).also {
            viewModelStore.put("chat-${viewModelStore.keys().size}", it)
        }

    @Test
    fun initBindsChatAndOnClearedUnbindsChat() = runTest {
        val driver = createDriver()
        val vm = createViewModel(driver)

        assertTrue(driver.executedCommands.contains(CoreCommand.BindChat(SESSION_ID)))
        assertTrue(vm.canAttach)

        viewModelStore.clear()
        val deadline = System.currentTimeMillis() + 2_000L
        while (!driver.executedCommands.contains(CoreCommand.UnbindChat(SESSION_ID)) && System.currentTimeMillis() < deadline) {
            Thread.sleep(10)
        }
        assertTrue(driver.executedCommands.contains(CoreCommand.UnbindChat(SESSION_ID)))
    }

    @Test
    fun foregroundLifecycleDispatchesSetForegroundAndMarkRead() = runTest {
        val driver = createDriver()
        val vm = createViewModel(driver)

        vm.onVisible()
        assertTrue(driver.executedCommands.contains(CoreCommand.SetForegroundChat(SESSION_ID)))
        assertTrue(driver.executedCommands.contains(CoreCommand.MarkChatAsRead(SESSION_ID)))

        vm.onHidden()
        assertTrue(driver.executedCommands.contains(CoreCommand.SetForegroundChat(null)))

        driver.clearRecordedCommands()
        vm.setForeground(true)
        assertEquals(listOf(CoreCommand.SetForegroundChat(SESSION_ID)), driver.executedCommands)

        driver.clearRecordedCommands()
        vm.setForeground(false)
        assertEquals(listOf(CoreCommand.SetForegroundChat(null)), driver.executedCommands)
    }

    @Test
    fun observesChatSnapshotLiveEventsAndTitle() = runTest {
        var currentMessages = listOf(
            ProjectedMessage(id = "m1", sessionId = SESSION_ID, role = "user", text = "Hi", createdAtMs = 100L),
        )
        var currentTitle = "Initial"
        val driver = createDriver(
            chatSnapshot = { ChatSnapshot(sessionId = SESSION_ID, messages = currentMessages) },
            chatsSnapshot = {
                ChatsSnapshot(
                    filter = SessionQueryFilter.All,
                    sessions = listOf(
                        JsonObject(
                            mapOf(
                                "id" to JsonPrimitive(SESSION_ID),
                                "title" to JsonPrimitive(currentTitle),
                            ),
                        ),
                    ),
                )
            },
        )
        val vm = createViewModel(driver)

        assertEquals("Initial", vm.title.value)
        assertEquals(listOf("Hi"), vm.chat.value?.messages?.map { it.content })

        driver.emitLive(LiveNotification.ChatDelta("other-session", "t-other", "ignored"))
        assertNull(vm.chat.value?.draft)

        driver.emitLive(LiveNotification.ChatDelta(SESSION_ID, "t-1", "Hel"))
        driver.emitLive(LiveNotification.ChatDelta(SESSION_ID, "t-1", "lo"))
        assertEquals("Hello", vm.chat.value?.draft?.text)

        driver.emitLive(LiveNotification.ChatPhase(SESSION_ID, "calling_tool", detail = "web_search", agent = "research"))
        assertEquals("calling_tool", vm.chat.value?.activeAgent?.phase)
        assertEquals("web_search", vm.chat.value?.activeAgent?.detail)

        driver.emitLive(LiveNotification.ChatDraftReset(SESSION_ID))
        assertNull(vm.chat.value?.draft)
        assertNull(vm.chat.value?.activeAgent)

        driver.emitLive(LiveNotification.ChatPhase(SESSION_ID, "thinking", detail = null, agent = "Dana"))
        assertEquals("Dana", vm.chat.value?.activeAgent?.agentType)
        driver.emitLive(LiveNotification.ChatPhase(SESSION_ID, "Waiting", detail = null, agent = null))
        assertNull(vm.chat.value?.activeAgent)

        currentMessages = currentMessages + ProjectedMessage(
            id = "m2",
            sessionId = SESSION_ID,
            role = "assistant",
            text = "Hello!",
            createdAtMs = 200L,
        )
        currentTitle = "Renamed"
        driver.emitEvent(DomainEventType.MessageCreated, DomainEvent.MessageCreated(SESSION_ID, "m2"))
        driver.emitEvent(DomainEventType.ChatUpdated, DomainEvent.ChatUpdated(SESSION_ID))

        assertEquals(listOf("Hi", "Hello!"), vm.chat.value?.messages?.map { it.content })
        assertEquals("Renamed", vm.title.value)
    }

    @Test
    fun turnFailedAndTopicAccessLostUpdateChatFlagsAndSendClearsLastError() = runTest {
        val driver = createDriver()
        val vm = createViewModel(driver)

        driver.emitEvent(
            DomainEventType.ChatTurnFailed,
            DomainEvent.ChatTurnFailed(
                sessionId = SESSION_ID,
                turnJobId = "tj-1",
                error = CoreError.InternalError(userMessage = "Turn failed"),
            ),
        )
        assertEquals("Turn failed", vm.chat.value?.lastError)

        vm.onDraftChange("Try again")
        vm.send()
        assertNull(vm.chat.value?.lastError)
        assertTrue(driver.executedCommands.contains(CoreCommand.SendMessage(SESSION_ID, "Try again")))

        driver.emitEvent(DomainEventType.TopicAccessLost, DomainEvent.TopicAccessLost("chat:$SESSION_ID"))
        assertTrue(vm.chat.value?.accessLost == true)
    }

    @Test
    fun dispatchesReplyModelOutboxPaginationAndStopCommands() = runTest {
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
        val driver = createDriver(
            chatSnapshot = {
                ChatSnapshot(
                    sessionId = SESSION_ID,
                    messages = listOf(
                        ProjectedMessage(
                            id = "local-1",
                            sessionId = SESSION_ID,
                            role = "user",
                            text = "Retry me",
                            deliveryStatus = MessageDeliveryStatus.Failed,
                            outboxId = "outbox-key-1",
                        ),
                    ),
                    hasMoreOlder = true,
                    olderCursor = "100|m-0",
                )
            },
            modelsSnapshot = { ModelsSnapshot(overview = overviewJson) },
        )
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.CreateShareLink -> CommandResultData.ShareLink(token = "tok", url = "https://nomi.test/s/tok")
                is CoreCommand.SetChatModel -> CommandResultData.Payload(
                    Json.parseToJsonElement("""{"key":"nomi:pro","label":"Nomi Pro"}"""),
                )
                else -> null
            }
        }
        val vm = createViewModel(driver)

        assertEquals("Nomi Fast", vm.composer.value.modelLabel)
        assertTrue(vm.hasMoreOlder.value)

        vm.selectModel("nomi:pro")
        assertEquals("Nomi Pro", vm.composer.value.modelLabel)
        assertTrue(driver.executedCommands.contains(CoreCommand.SetChatModel(SESSION_ID, "nomi:pro")))

        vm.loadOlder()
        assertTrue(driver.executedCommands.contains(CoreCommand.LoadOlderMessages(SESSION_ID, beforeCursor = "100|m-0")))

        vm.retrySend("local-1")
        assertTrue(driver.executedCommands.contains(CoreCommand.RetryOutboxMessage("outbox-key-1")))

        vm.discardSend("local-1")
        assertTrue(driver.executedCommands.contains(CoreCommand.DiscardOutboxMessage("outbox-key-1")))

        vm.rate("r-1", RATING_UP)
        assertTrue(driver.executedCommands.contains(CoreCommand.SetMessageFeedback(SESSION_ID, "r-1", RATING_UP, null)))

        vm.sendDislike("r-1", Dislike(listOf(DislikeReason.Inaccurate), "Wrong date", includeChat = true))
        assertTrue(driver.executedCommands.contains(CoreCommand.SetMessageFeedback(SESSION_ID, "r-1", RATING_DOWN, "Wrong date")))

        vm.deleteReply("r-1")
        assertTrue(driver.executedCommands.contains(CoreCommand.DeleteMessage(SESSION_ID, "r-1")))

        vm.regenerate("r-1", RegenerateStyle.List)
        assertTrue(driver.executedCommands.contains(CoreCommand.RegenerateMessage(SESSION_ID, "r-1", DriverRegenerateStyle.Simpler)))

        var sharedUrl: String? = null
        vm.shareReply("r-1") { sharedUrl = it }
        assertEquals("https://nomi.test/s/tok", sharedUrl)
        assertTrue(driver.executedCommands.contains(CoreCommand.CreateShareLink(SESSION_ID, "r-1")))

        vm.stopTurn()
        assertTrue(driver.executedCommands.contains(CoreCommand.StopChatTurn(SESSION_ID)))
    }

    @Test
    fun resolveApprovalMarksSentAndMapsConflictErrorToExpired() = runTest {
        val driver = createDriver()
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.ApproveToolCall -> {
                    if (cmd.approvalId == "a-expired") {
                        throw CoreDriverException(CoreError.ConflictError(code = "expired", userMessage = "Already decided"))
                    }
                    CommandResultData.Accepted
                }
                else -> null
            }
        }
        val vm = createViewModel(driver)

        vm.resolveApproval("a-ok", approve = true, remember = false)
        assertEquals(true, vm.approvals.value["a-ok"]?.sent)
        assertEquals(false, vm.approvals.value["a-ok"]?.expired)
        assertTrue(driver.executedCommands.contains(CoreCommand.ApproveToolCall(SESSION_ID, "a-ok", approved = true)))

        vm.resolveApproval("a-expired", approve = false, remember = false)
        assertEquals(true, vm.approvals.value["a-expired"]?.expired)
        assertFalse(vm.approvals.value["a-expired"]?.sent == true)
        assertNull(vm.approvals.value["a-expired"]?.error)
    }

    @Test
    fun sendImmediatelyShowsThinkingActivityAndRefreshesModelsAndStopClearsIt() = runTest {
        val driver = createDriver()
        val vm = createViewModel(driver)

        assertTrue(driver.executedCommands.contains(CoreCommand.Refresh(ai.nomi.driver.SyncScope.Models)))

        vm.onDraftChange("okay check")
        vm.send()
        assertEquals("thinking", vm.chat.value?.activeAgent?.phase)

        driver.emitLive(LiveNotification.ChatThinkingDelta(SESSION_ID, "t-1", "Looking up "))
        driver.emitLive(LiveNotification.ChatThinkingDelta(SESSION_ID, "t-1", "Jakarta weather"))
        assertEquals("Looking up Jakarta weather", vm.chat.value?.liveThinking)

        driver.emitLive(
            LiveNotification.ChatPhase(
                sessionId = SESSION_ID,
                phase = "calling_tool",
                detail = "web_search",
                subject = "Jakarta forecast",
                agent = "Nomi",
            ),
        )
        assertEquals("Jakarta forecast", vm.chat.value?.activeAgent?.subject)

        vm.stopTurn()
        assertNull(vm.chat.value?.activeAgent)
        assertNull(vm.chat.value?.liveThinking)
        assertTrue(driver.executedCommands.contains(CoreCommand.StopChatTurn(SESSION_ID)))
    }
}

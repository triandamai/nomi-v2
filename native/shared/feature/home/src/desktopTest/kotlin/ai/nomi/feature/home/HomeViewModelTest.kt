package ai.nomi.feature.home

import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppStateStore
import ai.nomi.data.CrewMemberDto
import ai.nomi.data.HomeSummaryDto
import ai.nomi.data.OutItemDto
import ai.nomi.data.SnapshotJson
import ai.nomi.driver.AttachmentScope
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.StagedAttachment
import ai.nomi.driver.StagedAttachmentState
import ai.nomi.driver.SyncScope
import ai.nomi.driver.ApplicationSnapshot
import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ChatsSnapshot
import ai.nomi.driver.HomeSnapshot
import ai.nomi.feature.files.PickedFile
import ai.nomi.feature.files.UploadStatus
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Before
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class HomeViewModelTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() {
        Dispatchers.setMain(dispatcher)
    }

    @After
    fun tearDown() {
        Dispatchers.resetMain()
    }

    private fun sessionJson(id: String, title: String, updatedAt: Long = 1000L) = buildJsonObject {
        put("id", id)
        put("title", title)
        put("last_message_preview", "Preview $id")
        put("updated_at", updatedAt)
        put("unread", false)
    }

    private fun crewMember(type: String, name: String, state: String) =
        CrewMemberDto(agentType = type, name = name, role = "$name role", state = state, status = state)

    private fun staged(localId: String, name: String, state: StagedAttachmentState, serverId: String? = null, error: CoreError? = null) =
        StagedAttachment(
            localId = localId,
            scope = "home",
            filename = name,
            mimeType = "application/pdf",
            byteLen = 1234L,
            sizeLabel = "1.2 KB",
            state = state,
            serverId = serverId,
            error = error,
        )

    @Test
    fun init_refreshes_home_and_sessions_and_maps_snapshots_and_app_state() = runTest(dispatcher) {
        val driver = FakeChatCoreDriver()
        val sessions = (1..8).map { sessionJson("s$it", "Chat $it", it.toLong()) }
        val summary = HomeSummaryDto(
            whileYouWereOut = listOf(OutItemDto("finished", "coding", "Shipped", "Done", "s1", "now")),
            whileYouWereOutTotal = 1,
        )
        val crew = listOf(
            crewMember("chitchat", "Nomi", "idle"),
            crewMember("coding", "Koda", "working"),
            crewMember("money", "Dana", "waiting"),
        )
        driver.setSnapshotProvider { query, _ ->
            when (query) {
                SnapshotQuery.Application -> SnapshotData.Application(
                    ApplicationSnapshot(
                        account = AccountSnapshot(
                            userId = "u1",
                            displayName = "Ana Lima",
                            preferences = buildJsonObject { put("home_layout", "classic") },
                        ),
                    ),
                )
                SnapshotQuery.Home -> SnapshotData.Home(
                    HomeSnapshot(
                        summary = SnapshotJson.encodeToJsonElement(summary),
                        orderedCrew = crew.map { SnapshotJson.encodeToJsonElement(it) },
                    ),
                )
                is SnapshotQuery.Chats -> {
                    assertEquals(SessionQueryFilter.All, query.filter)
                    SnapshotData.Chats(ChatsSnapshot(filter = query.filter, sessions = sessions))
                }
                else -> SnapshotData.Attachments(emptyList())
            }
        }
        val appState = AppStateStore(backgroundScope, driver, DeviceDescriptor(platform = "desktop", appVersion = "1.0.0"))
        appState.bootstrap()

        val vm = HomeViewModel(driver = driver, appState = appState, hourOfDay = { 9 })
        val collector = backgroundScope.launch { vm.state.collect() }

        assertTrue(driver.executedCommands.any { it == CoreCommand.Refresh(SyncScope.Home) })
        assertTrue(driver.executedCommands.any { it == CoreCommand.Refresh(SyncScope.Sessions) })

        val state = vm.state.value
        assertEquals("Morning, Ana.", state.greeting)
        assertEquals("classic", state.homeLayout)
        assertEquals(listOf("Koda", "Dana", "Nomi"), state.crew.map { it.name })
        assertEquals("Your crew is working in 1 chat.", state.subtitle)
        assertEquals(summary, state.summary)
        assertEquals(6, state.recent.size)
        assertEquals(listOf("s1", "s2", "s3", "s4", "s5", "s6"), state.recent.map { it.id })
        collector.cancel()
    }

    @Test
    fun startChat_creates_chat_sends_message_with_staged_attachment_ids_and_refreshes() = runTest(dispatcher) {
        val driver = FakeChatCoreDriver()
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.StageAttachment -> CommandResultData.Payload(
                    SnapshotJson.encodeToJsonElement(
                        staged("local-1", cmd.filename, StagedAttachmentState.Ready, serverId = "srv-1"),
                    ),
                )
                is CoreCommand.CreateChat -> CommandResultData.Created("chat-42")
                is CoreCommand.SendMessage -> CommandResultData.Queued("msg-local")
                else -> null
            }
        }
        val vm = HomeViewModel(driver = driver, hourOfDay = { 14 })
        assertTrue(vm.canAttach)

        vm.onDraftChange("  Review this PDF  ")
        vm.attach(listOf(PickedFile("report.pdf", "application/pdf", 1234L) { byteArrayOf(1, 2, 3) }))
        assertEquals(UploadStatus.Ready, vm.files.value.single().status)

        var startedId: String? = null
        driver.clearRecordedCommands()
        vm.startChat { startedId = it }

        assertEquals("chat-42", startedId)
        assertEquals("", vm.state.value.draft)
        assertTrue(vm.files.value.isEmpty())
        assertEquals(CoreCommand.CreateChat(), driver.executedCommands[0])
        assertEquals(
            CoreCommand.SendMessage(sessionId = "chat-42", text = "Review this PDF", attachmentIds = listOf("local-1")),
            driver.executedCommands[1],
        )
        assertTrue(driver.executedCommands.any { it == CoreCommand.Refresh(SyncScope.Sessions) })
        assertTrue(driver.executedCommands.none { it is CoreCommand.RemoveAttachment })
    }

    @Test
    fun startChat_allows_attachment_only_message() = runTest(dispatcher) {
        val driver = FakeChatCoreDriver()
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.StageAttachment -> CommandResultData.Payload(
                    SnapshotJson.encodeToJsonElement(
                        staged("local-only", cmd.filename, StagedAttachmentState.Ready, serverId = "srv-only"),
                    ),
                )
                is CoreCommand.CreateChat -> CommandResultData.Created("chat-99")
                is CoreCommand.SendMessage -> CommandResultData.Queued("msg-local")
                else -> null
            }
        }
        val vm = HomeViewModel(driver = driver)
        vm.attach(listOf(PickedFile("note.pdf", "application/pdf", 10L) { byteArrayOf(1) }))
        driver.clearRecordedCommands()

        var startedId: String? = null
        vm.startChat { startedId = it }

        assertEquals("chat-99", startedId)
        val sent = driver.executedCommands.filterIsInstance<CoreCommand.SendMessage>().single()
        assertEquals("", sent.text)
        assertEquals(listOf("local-only"), sent.attachmentIds)
    }

    @Test
    fun startChat_is_blocked_while_file_is_uploading() = runTest(dispatcher) {
        val gate = CompletableDeferred<Unit>()
        val driver = FakeChatCoreDriver()
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.StageAttachment -> {
                    gate.await()
                    CommandResultData.Payload(
                        SnapshotJson.encodeToJsonElement(
                            staged("local-1", cmd.filename, StagedAttachmentState.Ready, serverId = "srv-1"),
                        ),
                    )
                }
                is CoreCommand.CreateChat -> CommandResultData.Created("chat-1")
                else -> null
            }
        }
        val vm = HomeViewModel(driver = driver)
        vm.onDraftChange("Hello")
        vm.attach(listOf(PickedFile("report.pdf", "application/pdf", 1234L) { byteArrayOf(1) }))
        driver.clearRecordedCommands()

        var started = false
        vm.startChat { started = true }

        assertEquals(false, started)
        assertTrue(driver.executedCommands.none { it is CoreCommand.CreateChat })
        gate.complete(Unit)
    }

    @Test
    fun startChat_reports_failure_and_releases_held_files_when_send_fails() = runTest(dispatcher) {
        val driver = FakeChatCoreDriver()
        val errorCenter = AppErrorCenter()
        driver.onCommand { cmd ->
            when (cmd) {
                is CoreCommand.StageAttachment -> CommandResultData.Payload(
                    SnapshotJson.encodeToJsonElement(
                        staged("local-1", cmd.filename, StagedAttachmentState.Ready, serverId = "srv-1"),
                    ),
                )
                is CoreCommand.CreateChat -> CommandResultData.Created("chat-fail")
                is CoreCommand.SendMessage -> throw CoreDriverException(
                    CoreError.NetworkError(NetworkErrorKind.Offline, userMessage = "offline"),
                )
                else -> null
            }
        }
        val vm = HomeViewModel(driver = driver, errorCenter = errorCenter)
        val collector = backgroundScope.launch { vm.state.collect() }
        vm.onDraftChange("Hello")
        vm.attach(listOf(PickedFile("report.pdf", "application/pdf", 10L) { byteArrayOf(1) }))
        vm.startChat {}

        assertEquals(false, vm.state.value.sending)
        assertNotNull(errorCenter.current.value)
        assertNull(vm.state.value.error)

        vm.removeFile(vm.files.value.single().key)
        assertTrue(vm.files.value.isEmpty(), "released file can be removed after failed send")
        assertTrue(driver.executedCommands.any { it == CoreCommand.RemoveAttachment(AttachmentScope.Home, "local-1") })
        collector.cancel()
    }

    @Test
    fun home_updates_when_sync_and_chat_events_arrive() = runTest(dispatcher) {
        val driver = FakeChatCoreDriver()
        var currentTitle = "Initial"
        var currentSessions = emptyList<kotlinx.serialization.json.JsonElement>()
        driver.setSnapshotProvider { query, _ ->
            when (query) {
                SnapshotQuery.Home -> SnapshotData.Home(
                    HomeSnapshot(
                        summary = SnapshotJson.encodeToJsonElement(
                            HomeSummaryDto(whileYouWereOut = listOf(OutItemDto("done", "coding", currentTitle, "", "s1", "now"))),
                        ),
                    ),
                )
                is SnapshotQuery.Chats -> SnapshotData.Chats(ChatsSnapshot(filter = query.filter, sessions = currentSessions))
                else -> SnapshotData.Attachments(emptyList())
            }
        }
        val vm = HomeViewModel(driver = driver)
        val collector = backgroundScope.launch { vm.state.collect() }

        assertEquals("Initial", vm.state.value.summary.whileYouWereOut.single().title)
        assertTrue(vm.state.value.recent.isEmpty())

        currentTitle = "Updated"
        driver.emitEvent(
            DomainEventType.SynchronizationCompleted,
            DomainEvent.SynchronizationCompleted(scope = "home"),
        )
        assertEquals("Updated", vm.state.value.summary.whileYouWereOut.single().title)

        currentSessions = listOf(sessionJson("s1", "Fresh chat"))
        driver.emitEvent(
            DomainEventType.ChatCreated,
            DomainEvent.ChatCreated(sessionId = "s1"),
        )
        assertEquals(listOf("Fresh chat"), vm.state.value.recent.map { it.title })
        collector.cancel()
    }
}

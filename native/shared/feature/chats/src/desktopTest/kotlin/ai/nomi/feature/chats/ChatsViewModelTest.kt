package ai.nomi.feature.chats

import ai.nomi.data.AppErrorCenter
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.ChatsSnapshot
import ai.nomi.driver.CommandOutcome
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.EventStreamItem
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.LiveFilter
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SnapshotResponse
import ai.nomi.driver.SyncScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class ChatsViewModelTest {
    @AfterTest
    fun tearDown() {
        Dispatchers.resetMain()
    }

    private fun sessionJson(
        id: String,
        title: String,
        preview: String = "hello",
        updatedAt: Long = 100L,
        unread: Boolean = false,
        projectId: String? = null,
    ) = buildJsonObject {
        put("id", id)
        put("title", title)
        put("last_message_preview", preview)
        put("updated_at", updatedAt)
        put("unread", unread)
        if (projectId != null) put("project_id", projectId)
    }

    private fun activityJson(
        agentSessionId: String,
        sessionId: String,
        agentType: String = "coding",
        phase: String = "thinking",
        detail: String? = "Scanning files",
        updatedAt: Long = 200L,
    ) = buildJsonObject {
        put("agent_session_id", agentSessionId)
        put("session_id", sessionId)
        put("agent_type", agentType)
        put("phase", phase)
        if (detail != null) put("detail", detail)
        put("updated_at", updatedAt)
    }

    private fun TestScope.installMain() {
        Dispatchers.setMain(UnconfinedTestDispatcher(testScheduler))
    }

    @Test
    fun initRefreshesAndObservesChatsWithoutProjectsPlusActiveActivities() = runTest {
        installMain()
        val driver = FakeChatCoreDriver()
        val queried = mutableListOf<SnapshotQuery>()
        driver.setSnapshotProvider { query, _ ->
            queried += query
            SnapshotData.Chats(
                ChatsSnapshot(
                    filter = SessionQueryFilter.All,
                    sessions = listOf(
                        sessionJson("s1", "Weekend plan", preview = "pack light", updatedAt = 10L, unread = true),
                        sessionJson("s2", "Project chat", projectId = "proj-1"),
                    ),
                    activeAgentActivities = listOf(
                        activityJson("a1", "s1", agentType = "nomi", phase = "writing"),
                    ),
                ),
            )
        }

        val vm = ChatsViewModel(driver = driver)
        val chatsJob = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.chats.collect {} }
        val actJob = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.activeActivities.collect {} }
        advanceUntilIdle()

        assertEquals(listOf<CoreCommand>(CoreCommand.Refresh(SyncScope.Sessions)), driver.executedCommands)
        assertEquals(listOf<SnapshotQuery>(SnapshotQuery.Chats(SessionQueryFilter.All)), queried)
        assertEquals(listOf("s1"), vm.chats.value?.map { it.id })
        assertEquals(true, vm.chats.value?.single()?.unread)
        assertEquals(listOf("a1"), vm.activeActivities.value.map { it.agentSessionId })
        assertEquals("writing", vm.activeActivities.value.single().phase)
        assertFalse(vm.refreshing.value)

        chatsJob.cancel()
        actJob.cancel()
    }

    @Test
    fun relevantEventsAndGapReloadWhileUnrelatedEventsAreIgnored() = runTest {
        installMain()
        val driver = FakeChatCoreDriver()
        var version = 1
        var snapshotCalls = 0
        driver.setSnapshotProvider { _, _ ->
            snapshotCalls++
            SnapshotData.Chats(
                ChatsSnapshot(
                    filter = SessionQueryFilter.All,
                    sessions = listOf(sessionJson("s$version", "Chat $version")),
                ),
            )
        }

        val vm = ChatsViewModel(driver = driver)
        val job = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.chats.collect {} }
        advanceUntilIdle()
        assertEquals(1, snapshotCalls)
        assertEquals(listOf("s1"), vm.chats.value?.map { it.id })

        // Unrelated events do not trigger a refetch.
        driver.emitEvent(DomainEventType.NotificationCreated, DomainEvent.NotificationCreated("n1"))
        driver.emitEvent(DomainEventType.SynchronizationCompleted, DomainEvent.SynchronizationCompleted(scope = "notifications"))
        advanceUntilIdle()
        assertEquals(1, snapshotCalls)

        // Relevant domain events trigger refetches.
        val relevant = listOf(
            DomainEventType.ChatCreated to DomainEvent.ChatCreated("s2"),
            DomainEventType.ChatUpdated to DomainEvent.ChatUpdated("s2"),
            DomainEventType.ChatDeleted to DomainEvent.ChatDeleted("s2"),
            DomainEventType.MessageCreated to DomainEvent.MessageCreated("s2", "m1"),
            DomainEventType.MessageUpdated to DomainEvent.MessageUpdated("s2", "m1"),
            DomainEventType.SynchronizationCompleted to DomainEvent.SynchronizationCompleted(scope = "sessions"),
            DomainEventType.SynchronizationCompleted to DomainEvent.SynchronizationCompleted(scope = "all"),
            DomainEventType.AccountChanged to DomainEvent.AccountChanged("u1"),
            DomainEventType.WorkspaceChanged to DomainEvent.WorkspaceChanged("org1"),
            DomainEventType.UserAuthenticated to DomainEvent.UserAuthenticated("u1"),
            DomainEventType.UserLoggedOut to DomainEvent.UserLoggedOut(ai.nomi.driver.SignOutReason.UserRequested),
        )
        for ((type, payload) in relevant) {
            version++
            driver.emitEvent(type, payload)
            advanceUntilIdle()
            assertEquals(listOf("s$version"), vm.chats.value?.map { it.id }, "Expected refetch for $payload")
        }

        version++
        driver.emitGap(expectedAfterSeq = 0L, earliestAvailableSeq = 99L, latestSeq = 99L)
        advanceUntilIdle()
        assertEquals(listOf("s$version"), vm.chats.value?.map { it.id })

        job.cancel()
    }

    @Test
    fun refreshPreventsOverlapReportsErrorsAndRetries() = runTest {
        installMain()
        val driver = FakeChatCoreDriver()
        val gate = CompletableDeferred<Unit>()
        var blockRefresh = true
        driver.onCommand { cmd ->
            if (cmd == CoreCommand.Refresh(SyncScope.Sessions) && blockRefresh) {
                gate.await()
            }
            CommandResultData.Accepted
        }
        val logs = mutableListOf<String>()
        val errorCenter = AppErrorCenter()

        val vm = ChatsViewModel(driver = driver, log = logs::add, errorCenter = errorCenter)
        assertTrue(vm.refreshing.value)

        // Overlapping refresh is ignored while the first one is in flight.
        vm.refresh()
        advanceUntilIdle()
        assertEquals(1, driver.executedCommands.size)

        blockRefresh = false
        gate.complete(Unit)
        advanceUntilIdle()
        assertFalse(vm.refreshing.value)
        assertNull(errorCenter.current.value)

        driver.failNextCommand(
            CoreError.NetworkError(kind = NetworkErrorKind.Offline, userMessage = "You appear to be offline."),
            retryable = true,
        )
        vm.refresh()
        advanceUntilIdle()

        assertFalse(vm.refreshing.value)
        assertTrue(logs.any { it.contains("chats: refresh failed") })
        val event = assertNotNull(errorCenter.current.value)
        errorCenter.dismiss()
        driver.clearRecordedCommands()
        assertNotNull(event.onRetry).invoke()
        advanceUntilIdle()
        assertEquals(listOf<CoreCommand>(CoreCommand.Refresh(SyncScope.Sessions)), driver.executedCommands)
    }

    @Test
    fun observeCancellationIsNotLoggedOrSwallowed() = runTest {
        installMain()
        val base = FakeChatCoreDriver()
        val cancelling = object : ChatCoreDriver by base {
            override suspend fun getSnapshot(query: SnapshotQuery): SnapshotResponse {
                throw CancellationException("caller cancelled")
            }

            override fun observeEvents(afterSeq: Long?, bufferCapacity: Int): Flow<EventStreamItem> =
                base.observeEvents(afterSeq, bufferCapacity)

            override fun observeLive(filter: LiveFilter, bufferCapacity: Int): Flow<LiveNotification> =
                base.observeLive(filter, bufferCapacity)

            override suspend fun execute(
                command: CoreCommand,
                expectedAccountId: String?,
                commandId: String,
            ): CommandOutcome = base.execute(command, expectedAccountId, commandId)
        }
        val logs = mutableListOf<String>()
        val errorCenter = AppErrorCenter()
        val vm = ChatsViewModel(driver = cancelling, log = logs::add, errorCenter = errorCenter)
        val job = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.chats.collect {} }
        advanceUntilIdle()

        assertNull(vm.chats.value)
        assertTrue(logs.none { it.contains("observe failed") })
        assertNull(errorCenter.current.value)

        job.cancel()
    }
}

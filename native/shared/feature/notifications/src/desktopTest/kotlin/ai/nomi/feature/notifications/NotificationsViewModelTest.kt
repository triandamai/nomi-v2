package ai.nomi.feature.notifications

import ai.nomi.data.AppErrorCenter
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandOutcome
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreError
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.EventStreamItem
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.LiveFilter
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.NetworkErrorKind
import ai.nomi.driver.NotificationCountsSnapshot
import ai.nomi.driver.NotificationFilter as DriverNotificationFilter
import ai.nomi.driver.NotificationsSnapshot
import ai.nomi.driver.SignOutReason
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SnapshotResponse
import ai.nomi.driver.SyncScope
import kotlinx.coroutines.CancellationException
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
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class NotificationsViewModelTest {
    @AfterTest
    fun tearDown() {
        Dispatchers.resetMain()
    }

    private fun notificationJson(
        id: String,
        kind: String = "deploy",
        title: String = "Build finished",
        body: String = "Ready to preview",
        link: String? = "/projects/1",
        createdAt: Long = 100L,
        readAt: Long? = null,
    ) = buildJsonObject {
        put("id", id)
        put("kind", kind)
        put("title", title)
        put("body", body)
        if (link != null) put("link", link)
        put("created_at", createdAt)
        if (readAt != null) put("read_at", readAt)
    }

    private fun TestScope.installMain() {
        Dispatchers.setMain(UnconfinedTestDispatcher(testScheduler))
    }

    @Test
    fun initRefreshesWithoutErrorCenterAndObservesItemsAndCounts() = runTest {
        installMain()
        val driver = FakeChatCoreDriver()
        driver.failNextCommand(
            CoreError.NetworkError(kind = NetworkErrorKind.Offline, userMessage = "Offline"),
            retryable = true,
        )
        val queried = mutableListOf<SnapshotQuery>()
        driver.setSnapshotProvider { query, _ ->
            queried += query
            SnapshotData.Notifications(
                NotificationsSnapshot(
                    filter = DriverNotificationFilter.All,
                    items = listOf(
                        notificationJson("n1", readAt = null),
                        notificationJson("n2", kind = "promo", title = "Offer", readAt = 50L),
                    ),
                    counts = NotificationCountsSnapshot(unread = 1, total = 2),
                ),
            )
        }
        val logs = mutableListOf<String>()
        val errorCenter = AppErrorCenter()

        val vm = NotificationsViewModel(driver = driver, log = logs::add, errorCenter = errorCenter)
        val itemsJob = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.items.collect {} }
        val countsJob = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.counts.collect {} }
        advanceUntilIdle()

        assertTrue(logs.any { it.contains("notifications: refresh failed") })
        assertNull(errorCenter.current.value)
        assertEquals(listOf<SnapshotQuery>(SnapshotQuery.Notifications(DriverNotificationFilter.All)), queried)
        assertEquals(listOf("n1", "n2"), vm.items.value?.map { it.id })
        assertEquals(NotificationCountsSnapshot(unread = 1, total = 2), vm.counts.value)

        driver.clearRecordedCommands()
        vm.refresh()
        advanceUntilIdle()
        assertEquals(listOf<CoreCommand>(CoreCommand.Refresh(SyncScope.Notifications)), driver.executedCommands)

        itemsJob.cancel()
        countsJob.cancel()
    }

    @Test
    fun commandsDispatchAndReportErrorsWithRetry() = runTest {
        installMain()
        val driver = FakeChatCoreDriver()
        val logs = mutableListOf<String>()
        val errorCenter = AppErrorCenter()
        val vm = NotificationsViewModel(driver = driver, log = logs::add, errorCenter = errorCenter)
        advanceUntilIdle()
        assertEquals(listOf<CoreCommand>(CoreCommand.Refresh(SyncScope.Notifications)), driver.executedCommands)

        driver.clearRecordedCommands()
        vm.markRead("n1")
        vm.markAllRead()
        vm.loadMore()
        advanceUntilIdle()
        assertEquals(
            listOf<CoreCommand>(
                CoreCommand.MarkNotificationRead("n1"),
                CoreCommand.MarkAllNotificationsRead,
                CoreCommand.LoadMoreNotifications,
            ),
            driver.executedCommands,
        )

        val cases = listOf(
            "mark read" to ({ vm.markRead("n9") } to CoreCommand.MarkNotificationRead("n9")),
            "mark all read" to ({ vm.markAllRead() } to CoreCommand.MarkAllNotificationsRead),
            "load more" to ({ vm.loadMore() } to CoreCommand.LoadMoreNotifications),
        )
        for ((label, pair) in cases) {
            val (action, expectedCommand) = pair
            driver.clearRecordedCommands()
            errorCenter.dismiss()
            driver.failNextCommand(
                CoreError.NetworkError(kind = NetworkErrorKind.Timeout, userMessage = "Timed out"),
                retryable = true,
            )
            action()
            advanceUntilIdle()
            assertTrue(logs.any { it.contains("notifications: $label failed") }, "Expected log for $label")
            val event = assertNotNull(errorCenter.current.value, "Expected errorCenter event for $label")
            errorCenter.dismiss()
            assertNotNull(event.onRetry, "Expected retry for $label").invoke()
            advanceUntilIdle()
            assertEquals(listOf(expectedCommand), driver.executedCommands)
        }
    }

    @Test
    fun relevantEventsAndGapReloadWhileUnrelatedEventsAreIgnored() = runTest {
        installMain()
        val driver = FakeChatCoreDriver()
        var version = 1
        var snapshotCalls = 0
        driver.setSnapshotProvider { _, _ ->
            snapshotCalls++
            SnapshotData.Notifications(
                NotificationsSnapshot(
                    filter = DriverNotificationFilter.All,
                    items = listOf(notificationJson("n$version", title = "Notice $version")),
                    counts = NotificationCountsSnapshot(unread = version.toLong(), total = version.toLong()),
                ),
            )
        }

        val vm = NotificationsViewModel(driver = driver)
        val job = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.items.collect {} }
        advanceUntilIdle()
        assertEquals(1, snapshotCalls)
        assertEquals(listOf("n1"), vm.items.value?.map { it.id })

        driver.emitEvent(DomainEventType.ChatCreated, DomainEvent.ChatCreated("s1"))
        driver.emitEvent(DomainEventType.SynchronizationCompleted, DomainEvent.SynchronizationCompleted(scope = "sessions"))
        advanceUntilIdle()
        assertEquals(1, snapshotCalls)

        val relevant = listOf(
            DomainEventType.NotificationCreated to DomainEvent.NotificationCreated("n2"),
            DomainEventType.NotificationsUpdated to DomainEvent.NotificationsUpdated(unreadCount = 2),
            DomainEventType.SynchronizationCompleted to DomainEvent.SynchronizationCompleted(scope = "notifications"),
            DomainEventType.SynchronizationCompleted to DomainEvent.SynchronizationCompleted(scope = "all"),
            DomainEventType.AccountChanged to DomainEvent.AccountChanged("u1"),
            DomainEventType.WorkspaceChanged to DomainEvent.WorkspaceChanged("org1"),
            DomainEventType.UserAuthenticated to DomainEvent.UserAuthenticated("u1"),
            DomainEventType.UserLoggedOut to DomainEvent.UserLoggedOut(SignOutReason.UserRequested),
        )
        for ((type, payload) in relevant) {
            version++
            driver.emitEvent(type, payload)
            advanceUntilIdle()
            assertEquals(listOf("n$version"), vm.items.value?.map { it.id }, "Expected refetch for $payload")
        }

        version++
        driver.emitGap(expectedAfterSeq = 0L, earliestAvailableSeq = 42L, latestSeq = 42L)
        advanceUntilIdle()
        assertEquals(listOf("n$version"), vm.items.value?.map { it.id })

        job.cancel()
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
        val vm = NotificationsViewModel(driver = cancelling, log = logs::add, errorCenter = errorCenter)
        val job = backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { vm.items.collect {} }
        advanceUntilIdle()

        assertNull(vm.items.value)
        assertTrue(logs.none { it.contains("observe failed") })
        assertNull(errorCenter.current.value)

        job.cancel()
    }
}
